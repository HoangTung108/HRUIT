//! C++ application build adapter using CMake. Process arguments are explicit.

use std::{
    io,
    path::{Path, PathBuf},
    process::{Command, Output},
};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum CxxProfile {
    #[default]
    Debug,
    Release,
}
impl CxxProfile {
    fn cmake_config(self) -> &'static str {
        match self {
            Self::Debug => "Debug",
            Self::Release => "Release",
        }
    }
}
#[derive(Clone, Debug)]
pub struct CxxBuildOptions {
    pub profile: CxxProfile,
    pub build_dir: PathBuf,
    pub generator: Option<String>,
}
impl Default for CxxBuildOptions {
    fn default() -> Self {
        Self {
            profile: CxxProfile::Debug,
            build_dir: PathBuf::from("build/hruit-cpp"),
            generator: None,
        }
    }
}
#[derive(Clone, Debug)]
pub struct CxxBuildReport {
    pub build_dir: PathBuf,
    pub output: Output,
}
#[derive(Debug)]
pub enum CxxError {
    Io(io::Error),
    MissingCMake,
    InvalidProject(PathBuf),
    Failed { code: Option<i32>, stderr: String },
}
impl std::fmt::Display for CxxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "C++ I/O error: {e}"),
            Self::MissingCMake => f.write_str("cmake was not found in PATH"),
            Self::InvalidProject(p) => write!(f, "CMakeLists.txt not found in {}", p.display()),
            Self::Failed { code, stderr } => write!(f, "C++ build failed ({code:?}): {stderr}"),
        }
    }
}
impl std::error::Error for CxxError {}
impl From<io::Error> for CxxError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}
pub fn build(
    project_root: impl AsRef<Path>,
    options: &CxxBuildOptions,
) -> Result<CxxBuildReport, CxxError> {
    let root = project_root.as_ref();
    if !root.join("CMakeLists.txt").is_file() {
        return Err(CxxError::InvalidProject(root.to_owned()));
    }
    let cmake = which("cmake").ok_or(CxxError::MissingCMake)?;
    std::fs::create_dir_all(&options.build_dir)?;
    let mut configure = Command::new(&cmake);
    configure
        .current_dir(root)
        .arg("-S")
        .arg(root)
        .arg("-B")
        .arg(&options.build_dir)
        .arg(format!(
            "-DCMAKE_BUILD_TYPE={}",
            options.profile.cmake_config()
        ));
    if let Some(generator) = &options.generator {
        configure.arg("-G").arg(generator);
    }
    ensure(configure.output()?)?;
    let mut compile = Command::new(cmake);
    compile
        .current_dir(root)
        .arg("--build")
        .arg(&options.build_dir)
        .arg("--config")
        .arg(options.profile.cmake_config());
    let output = ensure(compile.output()?)?;
    Ok(CxxBuildReport {
        build_dir: options.build_dir.clone(),
        output,
    })
}
fn ensure(output: Output) -> Result<Output, CxxError> {
    if output.status.success() {
        Ok(output)
    } else {
        Err(CxxError::Failed {
            code: output.status.code(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        })
    }
}
fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| {
            dir.join(if cfg!(windows) {
                format!("{name}.exe")
            } else {
                name.to_owned()
            })
        })
        .find(|path| path.is_file())
}
