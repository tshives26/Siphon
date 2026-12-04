//! Keeps up to `max_concurrent` downloads running and starts the next
//! queued file whenever one finishes.

use super::{worker, Engine, State};
use std::sync::Arc;
use std::time::Duration;
use tauri::Emitter;
use tokio::sync::watch;

pub fn start(engine: Arc<Engine>) {
    let e = engine.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            fill_slots(&e);
            e.wake.notified().await;
        }
    });

    // Overall speed and time left, once a second.
    tauri::async_runtime::spawn(async move {
        let mut tick = tokio::time::interval(Duration::from_secs(1));
        loop {
            tick.tick().await;
            if let Some(summary) = engine.summary() {
                let _ = engine.app.emit("batch_summary", summary);
            }
        }
    });
}

fn fill_slots(engine: &Arc<Engine>) {
    let max = engine.settings().max_concurrent as usize;
    let mut started = Vec::new();
    {
        let mut guard = engine.inner.lock().unwrap();
        let inner = &mut *guard;
        let mut active = inner.items.iter().filter(|i| i.state == State::Downloading).count();
        for it in inner.items.iter_mut() {
            if active >= max {
                break;
            }
            if it.state != State::Queued {
                continue;
            }
            it.state = State::Downloading;
            it.idle();
            let (stop, watch) = watch::channel(0u8);
            inner.running.insert(it.id, stop);
            started.push((it.clone(), watch));
            active += 1;
        }
        if !started.is_empty() {
            inner.busy = true;
        }
    }
    for (item, stop) in started {
        engine.persist(&item);
        engine.announce(&item);
        tauri::async_runtime::spawn(worker::run(engine.clone(), item.id, stop));
    }
}
