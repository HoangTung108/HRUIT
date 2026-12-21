//! Thread-safe runtime services shared by games, apps and editor clients.
//! No GUI or platform types are exposed here.
use std::{
    sync::{mpsc, Arc, Mutex},
    thread,
};

/// A small, bounded worker pool. Jobs must be `Send + 'static` and never touch UI state.
pub struct JobSystem {
    sender: mpsc::Sender<Message>,
    workers: Vec<thread::JoinHandle<()>>,
}
enum Message { Run(Box<dyn FnOnce() + Send + 'static>), Stop }
impl JobSystem {
    pub fn new(worker_count: usize) -> Self {
        let count = worker_count.max(1);
        let (sender, receiver) = mpsc::channel::<Message>();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..count).map(|_| {
            let receiver = Arc::clone(&receiver);
            thread::Builder::new().name("hruit-worker".into()).spawn(move || loop {
                let message = receiver.lock().expect("job queue poisoned").recv();
                match message {
                    Ok(Message::Run(job)) => job(),
                    Ok(Message::Stop) | Err(_) => break,
                }
            }).expect("failed to create Hruit worker")
        }).collect();
        Self { sender, workers }
    }
    pub fn submit<T, F>(&self, job: F) -> JobHandle<T>
    where T: Send + 'static, F: FnOnce() -> T + Send + 'static {
        let (tx, rx) = mpsc::sync_channel(1);
        self.sender.send(Message::Run(Box::new(move || { let _ = tx.send(job()); })))
            .expect("Hruit job system has been shut down");
        JobHandle { receiver: rx }
    }
    pub fn dispatch<F>(&self, job: F) where F: FnOnce() + Send + 'static {
        self.sender.send(Message::Run(Box::new(job))).expect("Hruit job system has been shut down");
    }
    pub fn worker_count(&self) -> usize { self.workers.len() }
}
impl Drop for JobSystem {
    fn drop(&mut self) {
        for _ in &self.workers { let _ = self.sender.send(Message::Stop); }
        while let Some(worker) = self.workers.pop() { let _ = worker.join(); }
    }
}
/// Result handle that can be polled or awaited by a blocking runtime boundary.
pub struct JobHandle<T> { receiver: mpsc::Receiver<T> }
impl<T> JobHandle<T> {
    pub fn try_recv(&self) -> Option<T> { self.receiver.try_recv().ok() }
    pub fn wait(self) -> T { self.receiver.recv().expect("Hruit job was cancelled") }
}
/// Main-thread callback queue. Workers enqueue callbacks; the owner drains them each frame.
#[derive(Clone, Default)]
pub struct CallbackQueue { queue: Arc<Mutex<Vec<Box<dyn FnOnce() + Send>>>> }
impl CallbackQueue {
    pub fn push<F: FnOnce() + Send + 'static>(&self, callback: F) { self.queue.lock().expect("callback queue poisoned").push(Box::new(callback)); }
    pub fn drain(&self) -> usize {
        let callbacks = std::mem::take(&mut *self.queue.lock().expect("callback queue poisoned"));
        let count = callbacks.len();
        callbacks.into_iter().for_each(|callback| callback());
        count
    }
    pub fn len(&self) -> usize { self.queue.lock().expect("callback queue poisoned").len() }
}
