//! Reproducible, non-destructive application packaging.

use crate::build::{BuildError, BuildOptions, BuildProfile, BuildSystem};
use crate::hra::{HraOptions, HraPackage};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug)]
pub struct PackageOptions {
    pub profile: BuildProfile,
    pub output_dir: PathBuf,
    pub locked: bool,
    pub offline: bool,
    pub assets_dir: Option<PathBuf>,
    pub features: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct PackageReport {
    pub output_dir: PathBuf,
    pub executable: PathBuf,
    pub manifest: PathBuf,
    pub resources: Option<PathBuf>,
}
#[derive(Debug)]
pub enum PackageError {
    Build(BuildError),
    Io(io::Error),
    MissingExecutable,
}
impl std::fmt::Display for PackageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Build(e) => write!(f, "{e}"),
            Self::Io(e) => write!(f, "package I/O error: {e}"),
            Self::MissingExecutable => write!(f, "cargo produced no executable"),
        }
    }
}
impl std::error::Error for PackageError {}
impl From<BuildError> for PackageError {
    fn from(value: BuildError) -> Self {
        Self::Build(value)
    }
}
impl From<io::Error> for PackageError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

pub fn package(
    project_root: impl AsRef<Path>,
    options: &PackageOptions,
) -> Result<PackageReport, PackageError> {
    let root = project_root.as_ref();
    let build = BuildSystem::new(root)?;
    let report = build.build(&BuildOptions {
        profile: options.profile,
        locked: options.locked,
        offline: options.offline,
        extra_features: options.features.clone(),
        ..Default::default()
    })?;
    let source = report.executable.ok_or(PackageError::MissingExecutable)?;
    fs::create_dir_all(&options.output_dir)?;
    let destination = options
        .output_dir
        .join(source.file_name().ok_or(PackageError::MissingExecutable)?);
    fs::copy(&source, &destination)?;
    let manifest = options.output_dir.join("hruit-package.toml");
    let resources = package_resources(root, options, &options.output_dir)?;
    let resource_name = resources
        .as_ref()
        .and_then(|path| path.file_name())
        .map(|name| name.to_string_lossy());
    let content = format!(
        "format = 1\nprofile = \"{:?}\"\nexecutable = \"{}\"\nresources = {}\nruntime = \"self-contained\"\n",
        options.profile,
        destination.file_name().unwrap().to_string_lossy(),
        resource_name
            .map(|name| format!("\"{name}\""))
            .unwrap_or_else(|| "none".into())
    );
    fs::write(&manifest, content)?;
    Ok(PackageReport {
        output_dir: options.output_dir.clone(),
        executable: destination,
        manifest,
        resources,
    })
}

fn package_resources(
    root: &Path,
    options: &PackageOptions,
    output: &Path,
) -> Result<Option<PathBuf>, PackageError> {
    let source = options
        .assets_dir
        .as_deref()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| root.join("assets"));
    if !source.is_dir() {
        return Ok(None);
    }
    let mut archive = HraPackage::new();
    collect_assets(&source, &source, &mut archive)?;
    let path = output.join("resources.hra");
    let bytes = archive
        .encode(HraOptions::default(), None)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    fs::write(&path, bytes)?;
    Ok(Some(path))
}

fn collect_assets(
    root: &Path,
    current: &Path,
    archive: &mut HraPackage,
) -> Result<(), PackageError> {
    for item in fs::read_dir(current)? {
        let item = item?;
        let path = item.path();
        let kind = item.file_type()?;
        if kind.is_dir() {
            collect_assets(root, &path, archive)?;
        } else if kind.is_file() {
            let relative = path.strip_prefix(root).map_err(|_| {
                io::Error::new(io::ErrorKind::InvalidData, "asset path escaped root")
            })?;
            archive
                .add(relative, fs::read(&path)?)
                .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
        }
    }
    Ok(())
}
