// SPDX-License-Identifier: GPL-3.0-or-later
//! Read-only capture-source telemetry, pinned to the process owning the stream.
use super::pulse;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};

#[derive(Clone, Default)]
pub(crate) struct CaptureSample {
    pub process: Option<u32>,
    pub source: Option<String>,
    pub muted: Option<bool>,
    pub peak: Option<f32>,
    pub history: super::History,
}
fn snapshot(client: &pulse::Client, process: u32) -> CaptureSample {
    let source = client.devices().0;
    CaptureSample {
        process: Some(process),
        source: source.as_ref().map(|d| d.name.clone()),
        muted: source.map(|d| d.muted),
        peak: client.peak(),
        history: Default::default(),
    }
}
pub(crate) fn capture_status(process: u32) -> Result<CaptureSample, String> {
    let client = pulse::Client::connect_capture(process)?;
    Ok(snapshot(&client, process))
}
pub(crate) struct CaptureMonitor {
    process: Arc<Mutex<Option<u32>>>,
    value: Arc<Mutex<CaptureSample>>,
    stop: Arc<AtomicBool>,
    worker: Option<thread::JoinHandle<()>>,
}
impl CaptureMonitor {
    pub fn start() -> Self {
        let process = Arc::new(Mutex::new(None));
        let value = Arc::new(Mutex::new(CaptureSample::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let (selected, sample, stopped) = (process.clone(), value.clone(), stop.clone());
        let worker = thread::spawn(move || {
            let mut pid = None;
            let mut client: Option<pulse::Client> = None;
            let mut retry = Instant::now();
            let mut identity = None;
            let mut history = super::History::default();
            let mut sampled = Instant::now();
            while !stopped.load(Ordering::Relaxed) {
                let want = *selected.lock().unwrap();
                if want != pid {
                    pid = want;
                    client = None;
                    retry = Instant::now();
                }
                let mut next = CaptureSample::default();
                if let Some(pid) = pid {
                    if client.is_none() && Instant::now() >= retry {
                        client = pulse::Client::connect_capture(pid).ok();
                        retry = Instant::now() + Duration::from_secs(2);
                    }
                    if let Some(c) = &mut client {
                        if c.tick(true).is_ok() {
                            next = snapshot(c, pid);
                        } else {
                            client = None;
                            retry = Instant::now() + Duration::from_secs(2);
                        }
                    }
                }
                let next_identity = next
                    .source
                    .as_ref()
                    .map(|source| (next.process, source.clone()));
                if next_identity != identity {
                    identity = next_identity;
                    history = super::History::default();
                }
                if sampled.elapsed() >= Duration::from_millis(40) {
                    if sampled.elapsed() > Duration::from_millis(120) {
                        history.push(None);
                    }
                    history.push(next.peak);
                    sampled = Instant::now();
                }
                next.history = history.clone();
                *sample.lock().unwrap() = next;
                thread::park_timeout(Duration::from_millis(20));
            }
        });
        Self {
            process,
            value,
            stop,
            worker: Some(worker),
        }
    }
    pub fn sample(&self, process: Option<u32>) -> CaptureSample {
        *self.process.lock().unwrap() = process;
        let value = self.value.lock().unwrap();
        if value.process == process {
            value.clone()
        } else {
            CaptureSample::default()
        }
    }
}
impl Drop for CaptureMonitor {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take() {
            worker.thread().unpark();
            let _ = worker.join();
        }
    }
}
