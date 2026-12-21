//! Build pipeline. Commands are passed as argument vectors, never through a shell.

use std::{
    ffi::OsString,
    io,
    path::{Path, PathBuf},
    process::{Command, ExitStatus, Output, Stdio},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum BuildProfile {
    #[default]
    Debug,
    Release,
}
impl BuildProfile {
    pub fn cargo_flag(self) -> Option<&'static str> {
        match self {
            Self::Debug => None,
            Self::Release => Some("--release"),
        }
    }
    pub fn folder(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Release => "release",
        }
    }
}

#[derive(Clone, Debug)]
pub struct BuildOptions {
    pub target: Option<BuildTarget>,
    pub profile: BuildProfile,
    pub locked: bool,
    pub offline: bool,
    pub extra_features: Vec<String>,
    pub jobs: Option<usize>,
}
impl Default for BuildOptions {
    fn default() -> Self {
        Self {
            target: None,
            profile: BuildProfile::Debug,
            locked: false,
            offline: false,
            extra_features: Vec::new(),
            jobs: None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BuildTarget {
    Bin(String),
    Example(String),
}

#[derive(Clone, Debug)]
pub struct BuildReport {
    pub profile: BuildProfile,
    pub target_dir: PathBuf,
    pub executable: Option<PathBuf>,
    pub output: Output,
}

#[derive(Debug)]
pub enum BuildError {
    Io(io::Error),
    Failed { code: Option<i32>, stderr: String },
    InvalidProject(PathBuf),
    ExecutableNotFound(PathBuf),
    AmbiguousExecutables,
}
impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "build I/O error: {e}"),
            Self::Failed { code, stderr } => write!(f, "cargo failed ({code:?}): {stderr}"),
            Self::InvalidProject(p) => write!(f, "not a Cargo project: {}", p.display()),
            Self::ExecutableNotFound(p) => write!(f, "built executable not found: {}", p.display()),
            Self::AmbiguousExecutables => {
                f.write_str("multiple executables: select --bin or --example")
            }
        }
    }
}
impl std::error::Error for BuildError {}
impl From<io::Error> for BuildError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

pub struct BuildSystem {
    root: PathBuf,
    cargo: OsString,
}
/// Resolve an application's workspace, or its closest standalone Cargo project.
pub fn project_root(start: impl AsRef<Path>) -> Result<PathBuf, BuildError> {
    let start = start.as_ref().canonicalize()?;
    let mut nearest = None;
    for dir in start.ancestors() {
        let manifest = dir.join("Cargo.toml");
        if manifest.is_file() {
            if nearest.is_none() {
                nearest = Some(dir.to_path_buf());
            }
            if std::fs::read_to_string(&manifest)?
                .lines()
                .any(|line| line.trim() == "[workspace]")
            {
                return Ok(dir.to_path_buf());
            }
        }
    }
    nearest.ok_or(BuildError::InvalidProject(start))
}
impl BuildSystem {
    pub fn new(root: impl Into<PathBuf>) -> Result<Self, BuildError> {
        let root = root.into();
        if !root.join("Cargo.toml").is_file() {
            return Err(BuildError::InvalidProject(root));
        }
        Ok(Self {
            root,
            cargo: OsString::from("cargo"),
        })
    }
    pub fn check(&self, options: &BuildOptions) -> Result<Output, BuildError> {
        self.run_cargo(options, "check", &[])
    }
    pub fn build(&self, options: &BuildOptions) -> Result<BuildReport, BuildError> {
        let mut output = self.run_cargo(
            options,
            "build",
            &["--message-format=json-render-diagnostics"],
        )?;
        let mut executables = Vec::new();
        let mut diagnostics = String::new();
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            if let Ok(message) = serde_json::from_str::<serde_json::Value>(line) {
                let runnable = message["target"]["kind"].as_array().is_some_and(|kinds| {
                    kinds.iter().any(|kind| kind == "bin" || kind == "example")
                });
                if message["reason"] == "compiler-artifact" && runnable {
                    if let Some(path) = message["executable"].as_str() {
                        executables.push(PathBuf::from(path));
                    }
                }
                if let Some(rendered) = message["message"]["rendered"].as_str() {
                    diagnostics.push_str(rendered);
                }
            }
        }
        executables.sort();
        executables.dedup();
        if executables.len() > 1 {
            return Err(BuildError::AmbiguousExecutables);
        }
        let executable = executables.pop();
        let target_dir = executable
            .as_ref()
            .and_then(|p| p.parent())
            .map(Path::to_path_buf)
            .unwrap_or_else(|| self.root.join("target").join(options.profile.folder()));
        output.stdout = diagnostics.into_bytes();
        Ok(BuildReport {
            profile: options.profile,
            target_dir,
            executable,
            output,
        })
    }
    pub fn run(&self, options: &BuildOptions, args: &[OsString]) -> Result<Output, BuildError> {
        let mut command = self.command(options, "run");
        if let Some(flag) = options.profile.cargo_flag() {
            command.arg(flag);
        }
        if !options.extra_features.is_empty() {
            command.args(["--features", &options.extra_features.join(",")]);
        }
        if let Some(jobs) = options.jobs {
            command.args(["--jobs", &jobs.to_string()]);
        }
        if !args.is_empty() {
            command.arg("--").args(args);
        }
        let output = command.output()?;
        self.ensure_success(output)
    }
    /// Runs with inherited stdin/stdout/stderr. This is the preferred Windows
    /// path for interactive apps: the child owns a real console stream and is
    /// not stopped by a parent waiting on captured pipes.
    pub fn run_interactive(
        &self,
        options: &BuildOptions,
        args: &[OsString],
    ) -> Result<ExitStatus, BuildError> {
        let mut command = self.command(options, "run");
        if let Some(flag) = options.profile.cargo_flag() {
            command.arg(flag);
        }
        if !options.extra_features.is_empty() {
            command.args(["--features", &options.extra_features.join(",")]);
        }
        if let Some(jobs) = options.jobs {
            command.args(["--jobs", &jobs.to_string()]);
        }
        if !args.is_empty() {
            command.arg("--").args(args);
        }
        let status = command
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()?
            .wait()?;
        if status.success() {
            Ok(status)
        } else {
            Err(BuildError::Failed {
                code: status.code(),
                stderr: String::from("interactive child exited with failure"),
            })
        }
    }
    fn run_cargo(
        &self,
        options: &BuildOptions,
        subcommand: &str,
        extra: &[&str],
    ) -> Result<Output, BuildError> {
        let mut command = self.command(options, subcommand);
        command.args(extra);
        if let Some(flag) = options.profile.cargo_flag() {
            if subcommand == "build" || subcommand == "check" {
                command.arg(flag);
            }
        }
        if !options.extra_features.is_empty() {
            command.args(["--features", &options.extra_features.join(",")]);
        }
        if let Some(jobs) = options.jobs {
            command.args(["--jobs", &jobs.to_string()]);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        self.ensure_success(command.output()?)
    }
    fn command(&self, options: &BuildOptions, subcommand: &str) -> Command {
        let mut command = Command::new(&self.cargo);
        command.current_dir(&self.root).arg(subcommand);
        match &options.target {
            Some(BuildTarget::Bin(name)) => {
                command.args(["--bin", name]);
            }
            Some(BuildTarget::Example(name)) => {
                command.args(["--example", name]);
            }
            None => {}
        }
        if options.locked {
            command.arg("--locked");
        }
        if options.offline {
            command.arg("--offline");
        }
        command
    }
    fn ensure_success(&self, output: Output) -> Result<Output, BuildError> {
        if output.status.success() {
            Ok(output)
        } else {
            let mut diagnostics = String::from_utf8_lossy(&output.stderr).into_owned();
            for line in String::from_utf8_lossy(&output.stdout).lines() {
                if let Ok(message) = serde_json::from_str::<serde_json::Value>(line) {
                    if let Some(rendered) = message["message"]["rendered"].as_str() {
                        diagnostics.push_str(rendered);
                    }
                }
            }
            Err(BuildError::Failed {
                code: output.status.code(),
                stderr: diagnostics,
            })
        }
    }
}
