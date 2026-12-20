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
    pub profile: BuildProfile,
    pub locked: bool,
    pub offline: bool,
    pub extra_features: Vec<String>,
    pub jobs: Option<usize>,
}
impl Default for BuildOptions {
    fn default() -> Self {
        Self {
            profile: BuildProfile::Debug,
            locked: false,
            offline: false,
            extra_features: Vec::new(),
            jobs: None,
        }
    }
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
}
impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "build I/O error: {e}"),
            Self::Failed { code, stderr } => write!(f, "cargo failed ({code:?}): {stderr}"),
            Self::InvalidProject(p) => write!(f, "not a Cargo project: {}", p.display()),
            Self::ExecutableNotFound(p) => write!(f, "built executable not found: {}", p.display()),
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
        let output = self.run_cargo(options, "build", &[])?;
        let executable = self.find_executable(options.profile);
        Ok(BuildReport {
            profile: options.profile,
            target_dir: self.root.join("target").join(options.profile.folder()),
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
            if subcommand == "build" {
                command.arg(flag);
            }
        }
        if !options.extra_features.is_empty() {
            command.args(["--features", &options.extra_features.join(",")]);
        }
        if let Some(jobs) = options.jobs {
            command.args(["--jobs", &jobs.to_string()]);
        }
        self.ensure_success(command.output()?)
    }
    fn command(&self, options: &BuildOptions, subcommand: &str) -> Command {
        let mut command = Command::new(&self.cargo);
        command.current_dir(&self.root).arg(subcommand);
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
            Err(BuildError::Failed {
                code: output.status.code(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            })
        }
    }
    fn find_executable(&self, profile: BuildProfile) -> Option<PathBuf> {
        let package = cargo_package_name(&self.root.join("Cargo.toml"))?;
        let mut path = self
            .root
            .join("target")
            .join(profile.folder())
            .join(package);
        if cfg!(windows) {
            path.set_extension("exe");
        }
        path.is_file().then_some(path)
    }
}
fn cargo_package_name(manifest: &Path) -> Option<String> {
    let text = std::fs::read_to_string(manifest).ok()?;
    text.lines().find_map(|line| {
        let line = line.trim();
        line.strip_prefix("name = \"")
            .and_then(|value| value.strip_suffix('"'))
            .map(str::to_owned)
    })
}
