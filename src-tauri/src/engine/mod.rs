//! The download engine: the queue in memory, backed by the database,
//! with a scheduler that keeps a set number of downloads running.

pub mod resume;
pub mod retry;
mod scheduler;
mod worker;

use crate::db::Db;
use crate::links;
use crate::naming;
use crate::settings::{self, Settings};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;
use tokio::sync::{watch, Notify, Semaphore};

pub const STOP_PAUSE: u8 = 1;
pub const STOP_CANCEL: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Queued,
    Downloading,
    Paused,
    Converting,
    Done,
    Failed,
    Cancelled,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Queued => "queued",
            State::Downloading => "downloading",
            State::Paused => "paused",
            State::Converting => "converting",
            State::Done => "done",
            State::Failed => "failed",
            State::Cancelled => "cancelled",
        }
    }

    pub fn parse(s: &str) -> State {
        match s {
            "queued" => State::Queued,
            "downloading" => State::Downloading,
            "paused" => State::Paused,
            "converting" => State::Converting,
            "done" => State::Done,
            "failed" => State::Failed,
            _ => State::Cancelled,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Item {
    pub id: i64,
    pub batch_id: i64,
    pub url: String,
    pub source_host: String,
    pub file_name: Option<String>,
    pub dest_path: Option<String>,
    pub state: State,
    pub bytes_total: Option<u64>,
    pub bytes_done: u64,
    #[serde(skip)]
    pub etag: Option<String>,
    #[serde(skip)]
    pub last_modified: Option<String>,
    pub attempts: u32,
    pub error: Option<String>,
    pub converted: bool,
    pub position: i64,
    /// Bytes per second over the last 5 seconds. Not saved.
    pub speed: u64,
    /// Seconds left. Not saved.
    pub eta: Option<u64>,
    /// Short live note such as "Retrying in 8 s". Not saved.
    pub note: Option<String>,
}

impl Item {
    pub fn new(id: i64, batch_id: i64, url: String, source_host: String, position: i64) -> Self {
        Self {
            id,
            batch_id,
            url,
            source_host,
            file_name: None,
            dest_path: None,
            state: State::Queued,
            bytes_total: None,
            bytes_done: 0,
            etag: None,
            last_modified: None,
            attempts: 0,
            error: None,
            converted: false,
            position,
            speed: 0,
            eta: None,
            note: None,
        }
    }

    fn idle(&mut self) {
        self.speed = 0;
        self.eta = None;
        self.note = None;
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct AddResult {
    pub added: usize,
    pub duplicates: usize,
    pub invalid: usize,
}

#[derive(Clone, Serialize)]
struct Progress {
    id: i64,
    bytes_done: u64,
    bytes_total: Option<u64>,
    speed: u64,
    eta: Option<u64>,
}

#[derive(Clone, Serialize)]
struct Summary {
    speed: u64,
    eta: Option<u64>,
}

/// How a worker's run ended.
pub enum Outcome {
    Done { path: PathBuf, converted: bool },
    Skipped,
    Paused,
    Cancelled,
    Failed(retry::Failure),
}

pub enum Claim {
    Path(PathBuf),
    Skip,
}

struct Inner {
    items: Vec<Item>,
    /// Stop switches for files that have a worker.
    running: HashMap<i64, watch::Sender<u8>>,
    /// True from the first started download until the queue runs dry.
    busy: bool,
}

/// One speed cap shared by every active download.
pub struct Limiter {
    rate: AtomicU64,
    bucket: Mutex<(f64, Instant)>,
}

impl Limiter {
    fn new(kbps: u64) -> Self {
        Self { rate: AtomicU64::new(kbps * 1024), bucket: Mutex::new((0.0, Instant::now())) }
    }

    fn set(&self, kbps: u64) {
        self.rate.store(kbps * 1024, Ordering::Relaxed);
    }

    /// Waits until `n` more bytes fit under the cap.
    pub async fn take(&self, n: usize) {
        let rate = self.rate.load(Ordering::Relaxed);
        if rate == 0 {
            return;
        }
        let wait = {
            let mut b = self.bucket.lock().unwrap();
            let now = Instant::now();
            let r = rate as f64;
            b.0 = (b.0 + now.duration_since(b.1).as_secs_f64() * r).min(r);
            b.1 = now;
            b.0 -= n as f64;
            if b.0 < 0.0 {
                Duration::from_secs_f64(-b.0 / r)
            } else {
                Duration::ZERO
            }
        };
        if !wait.is_zero() {
            tokio::time::sleep(wait).await;
        }
    }
}

pub struct Engine {
    pub app: AppHandle,
    db: Mutex<Db>,
    inner: Mutex<Inner>,
    settings: RwLock<Settings>,
    pub client: reqwest::Client,
    wake: Notify,
    pub limiter: Limiter,
    pub convert_slots: Semaphore,
}

impl Engine {
    /// Opens the saved queue and starts the scheduler. Nothing downloads
    /// until the user resumes, unless "resume on launch" is on.
    pub fn start(app: AppHandle) -> Result<Arc<Engine>, Box<dyn std::error::Error>> {
        let settings = settings::load(&app);
        let data = app.path().app_data_dir()?;
        std::fs::create_dir_all(&data)?;
        let mut db = Db::open(&data.join("siphon.db"))?;

        let mut items = db.load()?;
        let mut changed = Vec::new();
        for it in items.iter_mut() {
            if matches!(it.state, State::Queued | State::Downloading | State::Converting) {
                it.state = if settings.resume_on_launch { State::Queued } else { State::Paused };
                changed.push(it.clone());
            }
            // Trust the bytes on disk over the last saved count.
            if matches!(it.state, State::Queued | State::Paused) {
                if let Some(dest) = &it.dest_path {
                    if let Ok(meta) = std::fs::metadata(resume::part_path(Path::new(dest))) {
                        it.bytes_done = meta.len();
                    }
                }
            }
        }
        db.save_many(&changed)?;

        let client = reqwest::Client::builder()
            .user_agent(concat!("Siphon/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(30))
            .build()?;

        let engine = Arc::new(Engine {
            limiter: Limiter::new(settings.speed_limit_kbps),
            app,
            db: Mutex::new(db),
            inner: Mutex::new(Inner { items, running: HashMap::new(), busy: false }),
            settings: RwLock::new(settings),
            client,
            wake: Notify::new(),
            convert_slots: Semaphore::new(2),
        });
        scheduler::start(engine.clone());
        Ok(engine)
    }

    // ---------- settings ----------

    pub fn settings(&self) -> Settings {
        self.settings.read().unwrap().clone()
    }

    pub fn set_settings(&self, new: Settings) -> Result<Settings, String> {
        let clean = new.clean(&settings::default_dir(&self.app));
        settings::save(&self.app, &clean)?;
        self.limiter.set(clean.speed_limit_kbps);
        *self.settings.write().unwrap() = clean.clone();
        self.wake.notify_one();
        Ok(clean)
    }

    // ---------- reading ----------

    pub fn queue(&self) -> Vec<Item> {
        self.inner.lock().unwrap().items.clone()
    }

    pub fn item(&self, id: i64) -> Option<Item> {
        self.inner.lock().unwrap().items.iter().find(|i| i.id == id).cloned()
    }

    // ---------- small helpers ----------

    fn persist(&self, it: &Item) {
        let _ = self.db.lock().unwrap().save(it);
    }

    fn announce(&self, it: &Item) {
        let _ = self.app.emit("item_state_changed", it);
    }

    fn queue_changed(&self) {
        let _ = self.app.emit("queue_changed", ());
    }

    /// Changes one item, saves it and tells the interface.
    pub fn update(&self, id: i64, change: impl FnOnce(&mut Item)) -> Option<Item> {
        let it = {
            let mut inner = self.inner.lock().unwrap();
            let it = inner.items.iter_mut().find(|i| i.id == id)?;
            change(it);
            it.clone()
        };
        self.persist(&it);
        self.announce(&it);
        Some(it)
    }

    /// Live progress: kept in memory and sent to the interface, not saved.
    pub fn progress(&self, id: i64, bytes_done: u64, bytes_total: Option<u64>, speed: u64, eta: Option<u64>) {
        {
            let mut inner = self.inner.lock().unwrap();
            if let Some(it) = inner.items.iter_mut().find(|i| i.id == id) {
                it.bytes_done = bytes_done;
                it.bytes_total = bytes_total;
                it.speed = speed;
                it.eta = eta;
            }
        }
        let _ = self.app.emit("item_progress", Progress { id, bytes_done, bytes_total, speed, eta });
    }

    pub fn save_progress(&self, id: i64, bytes_done: u64) {
        let _ = self.db.lock().unwrap().progress(id, bytes_done);
    }

    /// A note under a downloading row, such as a retry countdown.
    pub fn note(&self, id: i64, note: Option<String>) {
        let it = {
            let mut inner = self.inner.lock().unwrap();
            let Some(it) = inner.items.iter_mut().find(|i| i.id == id) else { return };
            it.note = note;
            it.speed = 0;
            it.eta = None;
            it.clone()
        };
        self.announce(&it);
    }

    // ---------- adding ----------

    pub fn add_links(&self, text: &str, csv: bool) -> Result<AddResult, String> {
        let found = links::extract(text, csv);
        let total = found.links.len();
        let fresh: Vec<(String, String)> = {
            let inner = self.inner.lock().unwrap();
            let have: HashSet<&str> = inner.items.iter().map(|i| i.url.as_str()).collect();
            found.links.into_iter().filter(|(url, _)| !have.contains(url.as_str())).collect()
        };
        let mut result = AddResult { added: 0, duplicates: found.duplicates + (total - fresh.len()), invalid: found.invalid };
        if fresh.is_empty() {
            return Ok(result);
        }
        let items = self.db.lock().unwrap().insert(&fresh).map_err(|e| e.to_string())?;
        result.added = items.len();
        self.inner.lock().unwrap().items.extend(items);
        self.queue_changed();
        self.wake.notify_one();
        Ok(result)
    }

    // ---------- per-file actions ----------

    pub fn pause(&self, id: i64) {
        let direct = {
            let mut inner = self.inner.lock().unwrap();
            if let Some(stop) = inner.running.get(&id) {
                let converting = inner.items.iter().any(|i| i.id == id && i.state == State::Converting);
                if !converting {
                    let _ = stop.send(STOP_PAUSE);
                }
                None
            } else {
                inner.items.iter_mut().find(|i| i.id == id && i.state == State::Queued).map(|it| {
                    it.state = State::Paused;
                    it.idle();
                    it.clone()
                })
            }
        };
        if let Some(it) = direct {
            self.persist(&it);
            self.announce(&it);
        }
    }

    pub fn resume(&self, id: i64) {
        let done = self.update_if(id, State::Paused, |it| it.state = State::Queued);
        if done {
            self.wake.notify_one();
        }
    }

    pub fn retry(&self, id: i64) {
        let done = self.update_if(id, State::Failed, |it| {
            it.state = State::Queued;
            it.attempts = 0;
            it.error = None;
        });
        if done {
            self.wake.notify_one();
        }
    }

    fn update_if(&self, id: i64, state: State, change: impl FnOnce(&mut Item)) -> bool {
        let it = {
            let mut inner = self.inner.lock().unwrap();
            let Some(it) = inner.items.iter_mut().find(|i| i.id == id && i.state == state) else { return false };
            change(it);
            it.idle();
            it.clone()
        };
        self.persist(&it);
        self.announce(&it);
        true
    }

    /// Stops a download and takes the file off the list. A finished file stays on disk.
    pub fn cancel(&self, id: i64) {
        let removed = {
            let mut inner = self.inner.lock().unwrap();
            if let Some(stop) = inner.running.get(&id) {
                let converting = inner.items.iter().any(|i| i.id == id && i.state == State::Converting);
                if !converting {
                    let _ = stop.send(STOP_CANCEL);
                }
                None
            } else {
                inner.items.iter().position(|i| i.id == id).map(|at| inner.items.remove(at))
            }
        };
        if let Some(it) = removed {
            self.forget(&[it]);
        }
    }

    /// Removes rows that are already out of memory: deletes partial files and updates the database.
    fn forget(&self, items: &[Item]) {
        for it in items {
            if it.state != State::Done {
                if let Some(dest) = &it.dest_path {
                    let _ = std::fs::remove_file(resume::part_path(Path::new(dest)));
                }
            }
        }
        let ids: Vec<i64> = items.iter().map(|i| i.id).collect();
        let _ = self.db.lock().unwrap().mark_cancelled(&ids);
        self.queue_changed();
        self.after_change();
    }

    // ---------- actions for everything ----------

    pub fn pause_all(&self) {
        let changed: Vec<Item> = {
            let mut inner = self.inner.lock().unwrap();
            let Inner { items, running, .. } = &mut *inner;
            let mut changed = Vec::new();
            for it in items.iter_mut() {
                match it.state {
                    State::Queued => {
                        it.state = State::Paused;
                        it.idle();
                        changed.push(it.clone());
                    }
                    State::Downloading => {
                        if let Some(stop) = running.get(&it.id) {
                            let _ = stop.send(STOP_PAUSE);
                        }
                    }
                    _ => {}
                }
            }
            changed
        };
        self.save_and_announce(&changed);
    }

    pub fn resume_all(&self) {
        self.switch_all(State::Paused, |it| it.state = State::Queued);
    }

    pub fn retry_failed(&self) {
        self.switch_all(State::Failed, |it| {
            it.state = State::Queued;
            it.attempts = 0;
            it.error = None;
        });
    }

    fn switch_all(&self, from: State, change: impl Fn(&mut Item)) {
        let changed: Vec<Item> = {
            let mut inner = self.inner.lock().unwrap();
            inner
                .items
                .iter_mut()
                .filter(|i| i.state == from)
                .map(|it| {
                    change(it);
                    it.idle();
                    it.clone()
                })
                .collect()
        };
        self.save_and_announce(&changed);
        self.wake.notify_one();
    }

    fn save_and_announce(&self, changed: &[Item]) {
        if changed.is_empty() {
            return;
        }
        let _ = self.db.lock().unwrap().save_many(changed);
        if changed.len() > 40 {
            self.queue_changed();
        } else {
            changed.iter().for_each(|it| self.announce(it));
        }
    }

    /// Cancels everything that has not finished. Done and failed rows stay.
    pub fn cancel_all(&self) {
        let removed: Vec<Item> = {
            let mut inner = self.inner.lock().unwrap();
            let Inner { items, running, .. } = &mut *inner;
            for (id, stop) in running.iter() {
                if items.iter().any(|i| i.id == *id && i.state == State::Downloading) {
                    let _ = stop.send(STOP_CANCEL);
                }
            }
            let mut removed = Vec::new();
            items.retain(|it| {
                let go = matches!(it.state, State::Queued | State::Paused);
                if go {
                    removed.push(it.clone());
                }
                !go
            });
            removed
        };
        if !removed.is_empty() {
            self.forget(&removed);
        }
    }

    pub fn clear_completed(&self) {
        let ids: Vec<i64> = {
            let mut inner = self.inner.lock().unwrap();
            let ids = inner.items.iter().filter(|i| i.state == State::Done).map(|i| i.id).collect();
            inner.items.retain(|i| i.state != State::Done);
            ids
        };
        if !ids.is_empty() {
            let _ = self.db.lock().unwrap().delete(&ids);
            self.queue_changed();
        }
    }

    // ---------- used by workers ----------

    /// Picks the final path for a new download and reserves it, following the name-conflict rule.
    pub fn claim_name(&self, id: i64, dir: &Path, name: &str, on_conflict: &str) -> Claim {
        let mut inner = self.inner.lock().unwrap();
        let claimed = |n: &str| {
            let p = dir.join(n);
            let p = p.to_string_lossy();
            inner
                .items
                .iter()
                .any(|i| i.id != id && i.state != State::Done && i.dest_path.as_deref().is_some_and(|d| d.eq_ignore_ascii_case(&p)))
        };
        let on_disk = |n: &str| dir.join(n).exists();
        let part_on_disk = |n: &str| resume::part_path(&dir.join(n)).exists();

        let chosen = match on_conflict {
            "skip" if on_disk(name) => return Claim::Skip,
            "overwrite" | "skip" => naming::unique_name(name, |n| claimed(n)),
            _ => naming::unique_name(name, |n| claimed(n) || on_disk(n) || part_on_disk(n)),
        };
        let path = dir.join(&chosen);
        if let Some(it) = inner.items.iter_mut().find(|i| i.id == id) {
            it.file_name = Some(chosen);
            it.dest_path = Some(path.to_string_lossy().into_owned());
        }
        Claim::Path(path)
    }

    /// Called once when a worker is finished with a file, however it ended.
    pub fn finish(&self, id: i64, outcome: Outcome) {
        let mut removed = None;
        let changed = {
            let mut inner = self.inner.lock().unwrap();
            inner.running.remove(&id);
            if let Outcome::Cancelled = outcome {
                if let Some(at) = inner.items.iter().position(|i| i.id == id) {
                    removed = Some(inner.items.remove(at));
                }
                None
            } else {
                inner.items.iter_mut().find(|i| i.id == id).map(|it| {
                    it.idle();
                    match outcome {
                        Outcome::Done { path, converted } => {
                            it.state = State::Done;
                            it.error = None;
                            it.converted = converted;
                            it.file_name = path.file_name().map(|n| n.to_string_lossy().into_owned());
                            it.dest_path = Some(path.to_string_lossy().into_owned());
                        }
                        Outcome::Skipped => {
                            it.state = State::Done;
                            it.error = Some("Skipped, the file already exists".into());
                        }
                        Outcome::Paused => it.state = State::Paused,
                        Outcome::Failed(f) => {
                            it.state = State::Failed;
                            it.error = Some(f.message().into());
                        }
                        Outcome::Cancelled => {}
                    }
                    it.clone()
                })
            }
        };
        if let Some(it) = changed {
            self.persist(&it);
            self.announce(&it);
        }
        if let Some(it) = removed {
            self.forget(&[it]);
            return;
        }
        self.after_change();
    }

    /// Starts the next file, and sends the "batch finished" notification when the queue runs dry.
    fn after_change(&self) {
        self.wake.notify_one();
        let finished = {
            let mut inner = self.inner.lock().unwrap();
            let pending = inner.items.iter().any(|i| matches!(i.state, State::Queued | State::Downloading | State::Converting));
            if !inner.busy || pending {
                None
            } else {
                inner.busy = false;
                let paused = inner.items.iter().any(|i| i.state == State::Paused);
                let done = inner.items.iter().filter(|i| i.state == State::Done).count();
                let failed = inner.items.iter().filter(|i| i.state == State::Failed).count();
                (!paused && done + failed > 0).then_some((done, failed))
            }
        };
        let Some((done, failed)) = finished else { return };
        let _ = self.app.emit("batch_summary", Summary { speed: 0, eta: None });
        if self.settings().notify_on_complete {
            let _ = self.app.notification().builder().title("Siphon").body(batch_message(done, failed)).show();
        }
    }

    /// Overall speed and time left, sent once a second while anything is running.
    fn summary(&self) -> Option<Summary> {
        let inner = self.inner.lock().unwrap();
        if !inner.busy {
            return None;
        }
        let mut speed = 0u64;
        let mut left = 0u64;
        let mut known = (0u64, 0u64);
        let mut unknown = 0u64;
        for it in &inner.items {
            if let Some(total) = it.bytes_total {
                known = (known.0 + total, known.1 + 1);
            }
            match it.state {
                State::Downloading | State::Queued => {
                    if it.state == State::Downloading {
                        speed += it.speed;
                    }
                    match it.bytes_total {
                        Some(total) => left += total.saturating_sub(it.bytes_done),
                        None => unknown += 1,
                    }
                }
                _ => {}
            }
        }
        // Files whose size is not known yet are assumed to be average.
        if known.1 > 0 {
            left += unknown * (known.0 / known.1);
        }
        let eta = (speed > 0).then(|| left / speed);
        Some(Summary { speed, eta })
    }
}

/// "120 files downloaded" or "119 downloaded, 1 needs attention".
pub fn batch_message(done: usize, failed: usize) -> String {
    if failed == 0 {
        format!("{done} {} downloaded", if done == 1 { "file" } else { "files" })
    } else {
        format!("{done} downloaded, {failed} {} attention", if failed == 1 { "needs" } else { "need" })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_wording() {
        assert_eq!(batch_message(120, 0), "120 files downloaded");
        assert_eq!(batch_message(1, 0), "1 file downloaded");
        assert_eq!(batch_message(119, 1), "119 downloaded, 1 needs attention");
        assert_eq!(batch_message(100, 4), "100 downloaded, 4 need attention");
    }

    #[test]
    fn states_round_trip() {
        for s in [State::Queued, State::Downloading, State::Paused, State::Converting, State::Done, State::Failed, State::Cancelled] {
            assert_eq!(State::parse(s.as_str()), s);
        }
    }
}
