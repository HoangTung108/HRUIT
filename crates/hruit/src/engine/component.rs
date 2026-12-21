use super::{object::ObjectId, time::Time};
use std::any::Any;

pub struct ComponentContext {
    pub object: ObjectId,
    pub time: Time,
}
pub trait Component: Any + Send {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn on_start(&mut self, _context: &mut ComponentContext) {}
    fn on_update(&mut self, _context: &mut ComponentContext) {}
}
impl<T: Any + Send> Component for T
where
    T: ComponentHooks,
{
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn on_start(&mut self, context: &mut ComponentContext) {
        ComponentHooks::on_start(self, context);
    }
    fn on_update(&mut self, context: &mut ComponentContext) {
        ComponentHooks::on_update(self, context);
    }
}
pub trait ComponentHooks: Any + Send {
    fn on_start(&mut self, _context: &mut ComponentContext) {}
    fn on_update(&mut self, _context: &mut ComponentContext) {}
}
