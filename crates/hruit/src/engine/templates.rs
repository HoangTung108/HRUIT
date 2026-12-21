//! Starter templates used by clients when creating a new object/script.
use std::path::Path;

/// A ready-to-edit Rust OOP behaviour source file.
pub const DEFAULT_BEHAVIOUR: &str = r#"use hruit::engine::{Behaviour, ScriptContext};

#[derive(Default)]
pub struct NewBehaviour {
    pub enabled: bool,
}

impl Behaviour for NewBehaviour {
    fn awake(&mut self, _ctx: &ScriptContext<'_>) {
        self.enabled = true;
    }

    fn update(&mut self, ctx: &ScriptContext<'_>) {
        let _object = ctx.object;
        let _delta = ctx.time.delta;
    }
}
"#;

#[derive(Debug)]
pub enum TemplateError { InvalidName, Io(std::io::Error) }
impl From<std::io::Error> for TemplateError { fn from(value: std::io::Error) -> Self { Self::Io(value) } }

/// Writes a new script file without overwriting an existing file.
pub fn create_script(path: impl AsRef<Path>, type_name: &str) -> Result<(), TemplateError> {
    if type_name.is_empty() || !type_name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(TemplateError::InvalidName);
    }
    let source = DEFAULT_BEHAVIOUR.replace("NewBehaviour", type_name);
    let path = path.as_ref();
    if path.exists() { return Err(TemplateError::Io(std::io::Error::new(std::io::ErrorKind::AlreadyExists, "script already exists"))); }
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent)?; }
    std::fs::write(path, source)?;
    Ok(())
}
