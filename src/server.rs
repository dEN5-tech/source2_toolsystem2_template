//! Control / RPC server and main-thread job queue.

use std::collections::VecDeque;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// Total engine frames observed via `ToolSystem2::run_frame`.
pub static FRAME_COUNT: AtomicU64 = AtomicU64::new(0);

static SERVER_RUNNING: AtomicBool = AtomicBool::new(false);
static MAIN_THREAD_JOBS: Mutex<VecDeque<Box<dyn FnOnce() + Send>>> = Mutex::new(VecDeque::new());

/// Starts the background control server if not already running.
pub fn start_server() {
    SERVER_RUNNING.store(true, Ordering::SeqCst);
}

/// Stops the background control server and clears pending main-thread jobs.
pub fn stop_server() {
    SERVER_RUNNING.store(false, Ordering::SeqCst);
    if let Ok(mut queue) = MAIN_THREAD_JOBS.lock() {
        queue.clear();
    }
}

/// Returns whether the control server is currently active.
pub fn is_running() -> bool {
    SERVER_RUNNING.load(Ordering::SeqCst)
}

/// Enqueues a closure to execute on the engine's main thread during `run_frame`.
pub fn enqueue_main_thread_job<F>(job: F)
where
    F: FnOnce() + Send + 'static,
{
    if let Ok(mut queue) = MAIN_THREAD_JOBS.lock() {
        queue.push_back(Box::new(job));
    }
}

/// Drains and executes all queued jobs on the engine's main thread.
pub fn drain_jobs_on_main_thread() {
    let jobs: Vec<Box<dyn FnOnce() + Send>> = match MAIN_THREAD_JOBS.lock() {
        Ok(mut queue) => queue.drain(..).collect(),
        Err(_) => return,
    };

    for job in jobs {
        job();
    }
}
