//! One download from start to finish: request, stream to `.part`,
//! rename, then convert if it is an EPUB.

use super::retry::{self, Failure};
use super::{resume, Claim, Engine, Outcome, State, STOP_CANCEL};
use crate::convert;
use futures_util::StreamExt;
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_RANGE, CONTENT_TYPE, ETAG, LAST_MODIFIED};
use reqwest::StatusCode;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::fs::{self, OpenOptions};
use tokio::io::AsyncWriteExt;
use tokio::sync::watch;
use tokio::time::timeout;

const STALL: Duration = Duration::from_secs(60);
const PROGRESS_EVERY: Duration = Duration::from_millis(250);
const SAVE_EVERY: Duration = Duration::from_secs(1);
const SPEED_WINDOW: Duration = Duration::from_secs(5);

enum Halt {
    /// The user paused or cancelled.
    Stop(u8),
    Fail(Failure, bool),
}

enum Got {
    File(PathBuf),
    Skipped,
}

fn fail(f: Failure) -> Halt {
    Halt::Fail(f, f.retryable())
}

/// Resolves when the user pauses or cancels this file.
async fn stopped(stop: &mut watch::Receiver<u8>) -> u8 {
    loop {
        let code = *stop.borrow();
        if code != 0 {
            return code;
        }
        if stop.changed().await.is_err() {
            std::future::pending::<()>().await;
        }
    }
}

fn outcome_for(code: u8) -> Outcome {
    if code == STOP_CANCEL {
        Outcome::Cancelled
    } else {
        Outcome::Paused
    }
}

/// Speed averaged over the last 5 seconds.
struct Meter {
    samples: VecDeque<(Instant, u64)>,
}

impl Meter {
    fn new(start: u64) -> Self {
        let mut samples = VecDeque::new();
        samples.push_back((Instant::now(), start));
        Self { samples }
    }

    fn sample(&mut self, done: u64, total: Option<u64>) -> (u64, Option<u64>) {
        let now = Instant::now();
        self.samples.push_back((now, done));
        while self.samples.len() > 2 && now.duration_since(self.samples[1].0) >= SPEED_WINDOW {
            self.samples.pop_front();
        }
        let (t0, b0) = self.samples[0];
        let secs = now.duration_since(t0).as_secs_f64();
        let speed = if secs > 0.2 { (done.saturating_sub(b0) as f64 / secs) as u64 } else { 0 };
        let eta = match total {
            Some(t) if speed > 0 => Some(t.saturating_sub(done) / speed),
            _ => None,
        };
        (speed, eta)
    }
}

pub async fn run(engine: Arc<Engine>, id: i64, mut stop: watch::Receiver<u8>) {
    let outcome = drive(&engine, id, &mut stop).await;
    engine.finish(id, outcome);
}

async fn drive(engine: &Arc<Engine>, id: i64, stop: &mut watch::Receiver<u8>) -> Outcome {
    loop {
        match download(engine, id, stop).await {
            Ok(Got::File(path)) => return after_download(engine, id, path).await,
            Ok(Got::Skipped) => return Outcome::Skipped,
            Err(Halt::Stop(code)) => return outcome_for(code),
            Err(Halt::Fail(failure, retryable)) => {
                let Some(it) = engine.update(id, |it| it.attempts += 1) else { return Outcome::Cancelled };
                if !retry::should_retry(retryable, it.attempts, engine.settings().retries) {
                    return Outcome::Failed(failure);
                }
                let wait = retry::delay(it.attempts);
                engine.note(id, Some(format!("{}, retrying in {} s", failure.message(), wait.as_secs())));
                tokio::select! {
                    _ = tokio::time::sleep(wait) => {}
                    code = stopped(stop) => return outcome_for(code),
                }
                engine.note(id, None);
            }
        }
    }
}

async fn download(engine: &Arc<Engine>, id: i64, stop: &mut watch::Receiver<u8>) -> Result<Got, Halt> {
    let Some(item) = engine.item(id) else { return Err(Halt::Stop(STOP_CANCEL)) };
    let settings = engine.settings();
    let known_dest = item.dest_path.as_ref().map(PathBuf::from);

    // Already on disk in full (for example a retry after a failed conversion).
    if let Some(dest) = &known_dest {
        let complete = item.bytes_done > 0 && item.bytes_total == Some(item.bytes_done);
        if complete && !resume::part_path(dest).exists() && dest.exists() {
            return Ok(Got::File(dest.clone()));
        }
    }

    let mut allow_resume = true;
    let (resp, mut offset) = loop {
        let mut offset = 0u64;
        if allow_resume {
            if let Some(dest) = &known_dest {
                if let Ok(meta) = fs::metadata(resume::part_path(dest)).await {
                    offset = meta.len();
                }
            }
        }
        let mut req = engine.client.get(&item.url);
        match resume::range_headers(offset, item.etag.as_deref(), item.last_modified.as_deref()) {
            Some(headers) => {
                for (name, value) in headers {
                    req = req.header(name, value);
                }
            }
            None => offset = 0,
        }
        let sent = tokio::select! {
            r = timeout(STALL, req.send()) => r,
            code = stopped(stop) => return Err(Halt::Stop(code)),
        };
        let resp = match sent {
            Err(_) => return Err(fail(Failure::Lost)),
            Ok(Err(e)) if e.is_connect() => return Err(fail(Failure::Connect)),
            Ok(Err(_)) => return Err(fail(Failure::Lost)),
            Ok(Ok(r)) => r,
        };
        // The server no longer has the range we asked for: start the file again.
        if resp.status() == StatusCode::RANGE_NOT_SATISFIABLE && offset > 0 {
            allow_resume = false;
            continue;
        }
        break (resp, offset);
    };

    let status = resp.status();
    if !status.is_success() {
        let (failure, retryable) = retry::for_status(status.as_u16());
        return Err(Halt::Fail(failure, retryable));
    }

    let header = |name: reqwest::header::HeaderName| resp.headers().get(name).and_then(|v| v.to_str().ok()).map(str::to_string);
    let content_range = header(CONTENT_RANGE);
    let resumed = status == StatusCode::PARTIAL_CONTENT
        && offset > 0
        && content_range.as_deref().and_then(resume::start_from_content_range) == Some(offset);
    if status == StatusCode::PARTIAL_CONTENT && !resumed {
        // A partial reply that does not line up with our file cannot be used.
        return Err(Halt::Fail(Failure::Server, true));
    }
    if !resumed {
        offset = 0;
    }
    let total = if resumed {
        content_range.as_deref().and_then(resume::total_from_content_range).or(resp.content_length().map(|n| n + offset))
    } else {
        resp.content_length()
    };
    let etag = header(ETAG);
    let last_modified = header(LAST_MODIFIED);

    // Decide where the file goes.
    let dest = match known_dest {
        Some(dest) => dest,
        None => {
            let name = crate::naming::pick_name(header(CONTENT_DISPOSITION).as_deref(), resp.url(), header(CONTENT_TYPE).as_deref());
            let dir = PathBuf::from(&settings.download_dir);
            if let Err(e) = fs::create_dir_all(&dir).await {
                return Err(fail(retry::for_io(&e)));
            }
            match engine.claim_name(id, &dir, &name, &settings.on_conflict) {
                Claim::Path(p) => p,
                Claim::Skip => return Ok(Got::Skipped),
            }
        }
    };
    if let Some(parent) = dest.parent() {
        if let Err(e) = fs::create_dir_all(parent).await {
            return Err(fail(retry::for_io(&e)));
        }
    }
    let part = resume::part_path(&dest);

    engine.update(id, |it| {
        it.etag = etag;
        it.last_modified = last_modified;
        it.bytes_total = total;
        it.bytes_done = offset;
    });

    let mut options = OpenOptions::new();
    if resumed {
        options.append(true);
    } else {
        options.write(true).create(true).truncate(true);
    }
    let mut file = options.open(&part).await.map_err(|e| fail(retry::for_io(&e)))?;

    let mut stream = resp.bytes_stream();
    let mut done = offset;
    let mut meter = Meter::new(done);
    let mut last_progress = Instant::now();
    let mut last_save = Instant::now();

    let ended: Result<(), Halt> = loop {
        let next = tokio::select! {
            biased;
            code = stopped(stop) => break Err(Halt::Stop(code)),
            n = timeout(STALL, stream.next()) => n,
        };
        let chunk = match next {
            Err(_) => break Err(fail(Failure::Lost)),
            Ok(None) => break Ok(()),
            Ok(Some(Err(_))) => break Err(fail(Failure::Lost)),
            Ok(Some(Ok(chunk))) => chunk,
        };
        tokio::select! {
            biased;
            code = stopped(stop) => break Err(Halt::Stop(code)),
            _ = engine.limiter.take(chunk.len()) => {}
        }
        if let Err(e) = file.write_all(&chunk).await {
            break Err(fail(retry::for_io(&e)));
        }
        done += chunk.len() as u64;
        if last_progress.elapsed() >= PROGRESS_EVERY {
            last_progress = Instant::now();
            let (speed, eta) = meter.sample(done, total);
            engine.progress(id, done, total, speed, eta);
        }
        if last_save.elapsed() >= SAVE_EVERY {
            last_save = Instant::now();
            engine.save_progress(id, done);
        }
    };

    let flushed = file.flush().await;
    drop(file);
    engine.progress(id, done, total, 0, None);
    engine.save_progress(id, done);
    ended?;
    if let Err(e) = flushed {
        return Err(fail(retry::for_io(&e)));
    }
    if total.is_some_and(|t| done < t) {
        return Err(fail(Failure::Lost));
    }

    if fs::metadata(&dest).await.is_ok() {
        // Only reachable with the "overwrite" rule.
        let _ = fs::remove_file(&dest).await;
    }
    fs::rename(&part, &dest).await.map_err(|e| fail(retry::for_io(&e)))?;
    engine.update(id, |it| {
        it.bytes_done = done;
        it.bytes_total = Some(done);
    });
    Ok(Got::File(dest))
}

/// EPUB files are converted to KEPUB when the setting is on.
async fn after_download(engine: &Arc<Engine>, id: i64, path: PathBuf) -> Outcome {
    let settings = engine.settings();
    if !(settings.convert_epub && convert::wants_conversion(&path)) {
        return Outcome::Done { path, converted: false };
    }
    engine.update(id, |it| {
        it.state = State::Converting;
        it.speed = 0;
        it.eta = None;
        it.note = None;
    });
    match convert::to_kepub(engine, &path, settings.on_conflict == "overwrite").await {
        Ok(out) => Outcome::Done { path: out, converted: true },
        Err(_) => Outcome::Failed(Failure::Convert),
    }
}
