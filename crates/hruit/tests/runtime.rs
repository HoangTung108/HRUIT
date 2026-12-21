use hruit::engine::{CallbackQueue, JobSystem};
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

#[test]
fn jobs_and_callbacks_are_safe_and_reusable() {
    let jobs = JobSystem::new(2);
    assert_eq!(jobs.submit(|| 2 + 2).wait(), 4);
    let callbacks = CallbackQueue::default();
    let value = Arc::new(AtomicUsize::new(0));
    let copy = Arc::clone(&value);
    callbacks.push(move || { copy.fetch_add(1, Ordering::SeqCst); });
    assert_eq!(callbacks.drain(), 1);
    assert_eq!(value.load(Ordering::SeqCst), 1);
}
