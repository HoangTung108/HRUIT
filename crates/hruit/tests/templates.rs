use hruit::engine::templates::{create_script, DEFAULT_BEHAVIOUR};

#[test]
fn new_script_template_is_oop_and_safe() {
    let root = std::env::temp_dir().join(format!("hruit-template-{}", std::process::id()));
    let path = root.join("PlayerController.rs");
    let _ = std::fs::remove_file(&path);
    create_script(&path, "PlayerController").unwrap();
    let source = std::fs::read_to_string(&path).unwrap();
    assert!(source.contains("impl Behaviour for PlayerController"));
    assert!(source.contains("ScriptContext"));
    assert!(DEFAULT_BEHAVIOUR.contains("impl Behaviour"));
    let _ = std::fs::remove_file(&path);
    let _ = std::fs::remove_dir(&root);
}
