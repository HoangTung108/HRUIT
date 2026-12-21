use hruit::engine::{Rotator, Script, ScriptComponent, ScriptContext};
use hruit::engine::component::ComponentHooks;
use hruit::engine::component::ComponentContext;
use hruit::engine::{ObjectId, Time};

#[test]
fn oop_script_has_instance_state_and_lifecycle() {
    let mut component = ScriptComponent::new(Rotator { speed: 2.0, updates: 0 });
    let time = Time::default();
    let mut context = ComponentContext { object: ObjectId(7), time };
    component.on_update(&mut context);
    component.on_update(&mut context);
    assert_eq!(component.script.updates, 2);
}

#[test]
fn script_trait_is_open_for_custom_types() {
    struct Counter(u32);
    impl Script for Counter { fn update(&mut self, _ctx: &ScriptContext<'_>) { self.0 += 1; } }
    let mut script = Counter(0);
    let time = Time::default();
    script.update(&ScriptContext { object: ObjectId(1), time: &time });
    assert_eq!(script.0, 1);
}
