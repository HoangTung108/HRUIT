//! Ordered main-thread systems. Heavy independent work can use Engine::jobs.
use super::Engine;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage { FixedUpdate, Update, LateUpdate }
pub trait Plugin: 'static { fn build(&self, engine: &mut Engine); }
pub(crate) struct System {
    pub name: String,
    pub stage: Stage,
    pub enabled: bool,
    pub callback: Box<dyn FnMut(&mut Engine) + Send>,
}
