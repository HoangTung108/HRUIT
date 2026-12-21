use std::collections::HashSet;
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Escape,
    Enter,
    Space,
    Left,
    Right,
    Up,
    Down,
    Character(char),
}
#[derive(Clone, Debug, Default)]
pub struct InputState {
    pressed: HashSet<Key>,
    just_pressed: HashSet<Key>,
}
impl InputState {
    pub fn press(&mut self, key: Key) {
        self.pressed.insert(key);
        self.just_pressed.insert(key);
    }
    pub fn release(&mut self, key: Key) {
        self.pressed.remove(&key);
    }
    pub fn is_pressed(&self, key: Key) -> bool {
        self.pressed.contains(&key)
    }
    pub fn was_pressed(&self, key: Key) -> bool {
        self.just_pressed.contains(&key)
    }
    pub fn end_frame(&mut self) {
        self.just_pressed.clear();
    }
    pub fn clear(&mut self) { self.pressed.clear(); self.just_pressed.clear(); }
    pub fn pressed_count(&self) -> usize { self.pressed.len() }
}
