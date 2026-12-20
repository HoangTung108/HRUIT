//! Small CLI facade for the build/package pipeline.

use crate::{
    build::{BuildOptions, BuildProfile, BuildSystem},
    cpp::{self, CxxBuildOptions, CxxProfile},
    hra::{HraOptions, HraPackage},
    package::{package, PackageOptions},
};
use std::{ffi::OsString, path::PathBuf};

#[derive(Debug)]
pub enum CliError {
    Usage(String),
    Build(crate::build::BuildError),
    Package(crate::package::PackageError),
    Cxx(crate::cpp::CxxError),
}
impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Usage(s) => f.write_str(s),
            Self::Build(e) => e.fmt(f),
            Self::Package(e) => e.fmt(f),
            Self::Cxx(e) => e.fmt(f),
        }
    }
}
impl std::error::Error for CliError {}
impl From<crate::build::BuildError> for CliError {
    fn from(value: crate::build::BuildError) -> Self {
        Self::Build(value)
    }
}
impl From<crate::package::PackageError> for CliError {
    fn from(value: crate::package::PackageError) -> Self {
        Self::Package(value)
    }
}
impl From<crate::cpp::CxxError> for CliError {
    fn from(value: crate::cpp::CxxError) -> Self {
        Self::Cxx(value)
    }
}
impl CliError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Usage(_) => 2,
            Self::Cxx(_) | Self::Build(_) | Self::Package(_) => 1,
        }
    }
}

pub fn run(mut args: impl Iterator<Item = OsString>) -> Result<(), CliError> {
    let _program = args.next();
    let command = args
        .next()
        .and_then(|v| v.into_string().ok())
        .unwrap_or_else(|| "help".into());
    let mut profile = BuildProfile::Debug;
    let mut locked = false;
    let mut offline = false;
    let mut output = PathBuf::from("dist");
    let mut features = Vec::new();
    let mut passthrough = Vec::new();
    while let Some(arg) = args.next() {
        match arg.to_string_lossy().as_ref() {
            "--release" => profile = BuildProfile::Release,
            "--locked" => locked = true,
            "--offline" => offline = true,
            "--wait" => {}
            "--features" => {
                let value = args.next().ok_or_else(|| {
                    CliError::Usage("--features requires a comma-separated list".into())
                })?;
                features.extend(
                    value
                        .to_string_lossy()
                        .split(',')
                        .filter(|name| !name.is_empty())
                        .map(str::to_owned),
                );
            }
            "--output" => {
                output = args
                    .next()
                    .ok_or_else(|| CliError::Usage("--output requires a path".into()))
                    .map(PathBuf::from)?
            }
            value if command == "run" => passthrough.push(OsString::from(value)),
            value => return Err(CliError::Usage(format!("unknown argument: {value}"))),
        }
    }
    match command.as_str() {
        "help" | "--help" | "-h" => {
            print_help();
            Ok(())
        }
        "check" => {
            let output = BuildSystem::new(".")?.check(&BuildOptions {
                profile,
                locked,
                offline,
                extra_features: features.clone(),
                ..Default::default()
            })?;
            print_output(&output);
            Ok(())
        }
        "build" => {
            let report = BuildSystem::new(".")?.build(&BuildOptions {
                profile,
                locked,
                offline,
                extra_features: features.clone(),
                ..Default::default()
            })?;
            print_output(&report.output);
            if let Some(path) = report.executable {
                println!("built: {}", path.display());
            }
            Ok(())
        }
        "run" => {
            let mut run_args = passthrough;
            if run_args.first().is_some_and(|value| value == "--") {
                run_args.remove(0);
            }
            BuildSystem::new(".")?.run_interactive(
                &BuildOptions {
                    profile,
                    locked,
                    offline,
                    extra_features: features.clone(),
                    ..Default::default()
                },
                &run_args,
            )?;
            Ok(())
        }
        "package" => {
            let report = package(
                ".",
                &PackageOptions {
                    profile,
                    output_dir: output,
                    locked,
                    offline,
                    assets_dir: None,
                    features,
                },
            )?;
            println!("package: {}", report.output_dir.display());
            println!("executable: {}", report.executable.display());
            Ok(())
        }
        "cpp-build" => {
            let report = cpp::build(
                "cpp",
                &CxxBuildOptions {
                    profile: if profile == BuildProfile::Release {
                        CxxProfile::Release
                    } else {
                        CxxProfile::Debug
                    },
                    ..Default::default()
                },
            )
            .map_err(CliError::Cxx)?;
            print_output(&report.output);
            println!("C++ build: {}", report.build_dir.display());
            Ok(())
        }
        "hra-pack" => {
            let mut archive = HraPackage::new();
            archive
                .add("hruit.txt", b"Hruit HRA package\n".to_vec())
                .map_err(|e| CliError::Usage(e.to_string()))?;
            let bytes = archive
                .encode(HraOptions { encrypt: false }, None)
                .map_err(|e| CliError::Usage(e.to_string()))?;
            std::fs::create_dir_all(&output).map_err(|e| CliError::Usage(e.to_string()))?;
            std::fs::write(output.join("app.hra"), bytes)
                .map_err(|e| CliError::Usage(e.to_string()))?;
            println!("HRA package: {}", output.join("app.hra").display());
            Ok(())
        }
        other => Err(CliError::Usage(format!(
            "unknown command: {other}\n\n{}",
            help_text()
        ))),
    }
}
fn print_output(output: &std::process::Output) {
    print!("{}", String::from_utf8_lossy(&output.stdout));
    eprint!("{}", String::from_utf8_lossy(&output.stderr));
}
fn help_text() -> &'static str {
    "hruit <check|build|run|package|cpp-build|hra-pack> [--release] [--locked] [--offline]\n  package supports: --output <dir> --features <a,b>\n  cpp-build builds ./cpp through CMake\n  run forwards remaining arguments after the command\n  HRA is Hruit's compact application/resource archive"
}
fn print_help() {
    println!("{help}", help = help_text());
}
