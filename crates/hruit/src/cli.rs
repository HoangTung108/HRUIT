//! Small CLI facade for the build/package pipeline.

use crate::{
    build::{BuildOptions, BuildProfile, BuildSystem, BuildTarget},
    cpp::{self, CxxBuildOptions, CxxProfile},
    hra::{HraOptions, HraPackage},
    package::{package_app, AppBuildOptions},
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
    let mut output = PathBuf::from("dist/app");
    let mut project = PathBuf::from(".");
    let mut target = None;
    let mut assets = None;
    let mut runtime_files = Vec::new();
    let mut scene_file = None;
    let mut features = Vec::new();
    let mut passthrough = Vec::new();
    while let Some(arg) = args.next() {
        match arg.to_string_lossy().as_ref() {
            "--" if command == "run" => {
                passthrough.extend(args);
                break;
            }
            "--bin" | "--example" => {
                if target.is_some() {
                    return Err(CliError::Usage("select one --bin or --example".into()));
                }
                let name = args
                    .next()
                    .and_then(|s| s.into_string().ok())
                    .ok_or_else(|| CliError::Usage("target name required".into()))?;
                target = Some(if arg == "--bin" {
                    BuildTarget::Bin(name)
                } else {
                    BuildTarget::Example(name)
                });
            }
            "--project" => {
                project = PathBuf::from(
                    args.next()
                        .ok_or_else(|| CliError::Usage("--project requires a directory".into()))?,
                );
            }
            "--assets" => {
                assets = Some(PathBuf::from(args.next().ok_or_else(|| {
                    CliError::Usage("--assets requires a directory".into())
                })?));
            }
            "--runtime" => {
                runtime_files
                    .push(PathBuf::from(args.next().ok_or_else(|| {
                        CliError::Usage("--runtime requires a file".into())
                    })?));
            }
            "--scene" => {
                scene_file =
                    Some(PathBuf::from(args.next().ok_or_else(|| {
                        CliError::Usage("--scene requires a JSON scene".into())
                    })?));
            }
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
            let output = BuildSystem::new(&project)?.check(&BuildOptions {
                target: target.clone(),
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
            let report = BuildSystem::new(&project)?.build(&BuildOptions {
                target: target.clone(),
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
            BuildSystem::new(&project)?.run_interactive(
                &BuildOptions {
                    target: target.clone(),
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
        "package" | "app-build" => {
            let mut generated_assets = Vec::new();
            if let Some(path) = scene_file {
                let path = if path.is_absolute() {
                    path
                } else {
                    project.join(path)
                };
                let bytes = std::fs::read(path).map_err(|e| CliError::Usage(e.to_string()))?;
                let scene = crate::player::PlayerScene::decode(&bytes).map_err(CliError::Usage)?;
                generated_assets.push((
                    PathBuf::from(crate::player::STARTUP_SCENE),
                    scene.encode().map_err(CliError::Usage)?,
                ));
            } else if target == Some(BuildTarget::Bin("hruit-player".into())) {
                generated_assets.push((
                    PathBuf::from(crate::player::STARTUP_SCENE),
                    crate::player::PlayerScene::default()
                        .encode()
                        .map_err(CliError::Usage)?,
                ));
            }
            let report = package_app(
                &project,
                &AppBuildOptions {
                    build: BuildOptions {
                        profile,
                        locked,
                        offline,
                        target,
                        extra_features: features,
                        ..Default::default()
                    },
                    output_dir: output,
                    assets_dir: assets,
                    runtime_files,
                    generated_assets,
                },
                |phase| println!("{phase}"),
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
    "hruit <check|build|run|package|app-build|cpp-build|hra-pack> [--release] [--locked] [--offline]\n  --project <dir> --bin <name> | --example <name> --features <a,b>\n  package/app-build: --output <new-dir> --assets <dir> --runtime <file> (repeatable) --scene <json>\n  bin hruit-player includes a default startup scene unless --scene is specified\n  run forwards arguments after --\n  HRA is Hruit's application/resource archive"
}
fn print_help() {
    println!("{help}", help = help_text());
}
