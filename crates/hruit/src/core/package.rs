//! Build, stage executable/resources, then publish a new application directory.
use crate::build::{BuildError, BuildOptions, BuildProfile, BuildSystem};
use crate::hra::{HraOptions, HraPackage};
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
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
pub struct AppBuildOptions {
    pub build: BuildOptions,
    pub output_dir: PathBuf,
    pub assets_dir: Option<PathBuf>,
    pub runtime_files: Vec<PathBuf>,
    pub generated_assets: Vec<(PathBuf, Vec<u8>)>,
}
#[derive(Clone, Debug)]
pub struct PackageReport {
    pub output_dir: PathBuf,
    pub executable: PathBuf,
    pub manifest: PathBuf,
    pub resources: Option<PathBuf>,
    pub resource_count: usize,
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
            Self::Io(e) => write!(f, "package: {e}"),
            Self::MissingExecutable => {
                write!(f, "no executable produced; select --bin or --example")
            }
        }
    }
}
impl std::error::Error for PackageError {}
impl From<BuildError> for PackageError {
    fn from(e: BuildError) -> Self {
        Self::Build(e)
    }
}
impl From<io::Error> for PackageError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
fn invalid(s: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, s.into())
}
pub fn package(root: impl AsRef<Path>, o: &PackageOptions) -> Result<PackageReport, PackageError> {
    package_app(
        root,
        &AppBuildOptions {
            build: BuildOptions {
                profile: o.profile,
                locked: o.locked,
                offline: o.offline,
                extra_features: o.features.clone(),
                ..Default::default()
            },
            output_dir: o.output_dir.clone(),
            assets_dir: o.assets_dir.clone(),
            runtime_files: vec![],
            generated_assets: vec![],
        },
        |_| {},
    )
}
pub fn package_app(
    root: impl AsRef<Path>,
    o: &AppBuildOptions,
    mut progress: impl FnMut(&str),
) -> Result<PackageReport, PackageError> {
    let root = root.as_ref().canonicalize()?;
    let output = if o.output_dir.is_absolute() {
        o.output_dir.clone()
    } else {
        root.join(&o.output_dir)
    };
    if output.exists() {
        return Err(invalid("output already exists; choose a new directory").into());
    }
    progress("Compiling application");
    let report = BuildSystem::new(&root)?.build(&o.build)?;
    let source = report.executable.ok_or(PackageError::MissingExecutable)?;
    progress("Packing resources");
    let assets = o
        .assets_dir
        .as_ref()
        .map(|p| {
            if p.is_absolute() {
                p.clone()
            } else {
                root.join(p)
            }
        })
        .unwrap_or_else(|| root.join("assets"));
    if o.assets_dir.is_some() && !assets.is_dir() {
        return Err(invalid("configured assets folder does not exist").into());
    }
    let mut archive = HraPackage::new();
    let mut names = BTreeSet::new();
    let mut payload_bytes = 0usize;
    if assets.is_dir() {
        collect_assets(
            &assets,
            &assets,
            &mut archive,
            &mut names,
            &mut payload_bytes,
        )?;
    }
    for (path, bytes) in &o.generated_assets {
        add_asset(
            &mut archive,
            &mut names,
            path,
            bytes.clone(),
            &mut payload_bytes,
        )?;
    }
    let resource_count = archive.entries.len();
    let bytes = archive
        .encode(HraOptions::default(), None)
        .map_err(|e| invalid(e.to_string()))?;
    if bytes.len() > 512 * 1024 * 1024 {
        return Err(invalid("bundle exceeds the 512 MiB runtime limit").into());
    }
    let parent = output
        .parent()
        .ok_or_else(|| invalid("output requires a parent directory"))?;
    fs::create_dir_all(parent)?;
    let parent = parent.canonicalize()?;
    if assets.exists() && parent.starts_with(assets.canonicalize()?) {
        return Err(invalid("output cannot be inside assets").into());
    }
    let output = parent.join(
        output
            .file_name()
            .ok_or_else(|| invalid("invalid output directory"))?,
    );
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let stage = parent.join(format!(".hruit-stage-{}-{nonce}", std::process::id()));
    fs::create_dir(&stage)?;
    let mut guard = Staging {
        path: stage.clone(),
        published: false,
    };
    progress("Staging executable and runtime files");
    let exe = source.file_name().ok_or(PackageError::MissingExecutable)?;
    let mut files = BTreeSet::from([
        exe.to_string_lossy().to_lowercase(),
        "resources.hra".into(),
        "hruit-package.json".into(),
    ]);
    fs::copy(&source, stage.join(exe))?;
    let mut runtime_names = Vec::new();
    for file in &o.runtime_files {
        let file = if file.is_absolute() {
            file.clone()
        } else {
            root.join(file)
        };
        let name = file
            .file_name()
            .ok_or_else(|| invalid("runtime file has no name"))?;
        if !files.insert(name.to_string_lossy().to_lowercase()) {
            return Err(invalid("duplicate runtime filename").into());
        }
        fs::copy(&file, stage.join(name))?;
        runtime_names.push(name.to_string_lossy().into_owned());
    }
    fs::write(stage.join("resources.hra"), bytes)?;
    let manifest = serde_json::json!({"format":1,"executable":exe.to_string_lossy(),"resources":"resources.hra",
 "resource_count":resource_count,"profile":o.build.profile.folder(),"os":std::env::consts::OS,
 "arch":std::env::consts::ARCH,"runtime_files":runtime_names,
 "requirements":"Compatible OS/GPU driver; supply application-owned third-party runtime DLLs explicitly"});
    fs::write(
        stage.join("hruit-package.json"),
        serde_json::to_vec_pretty(&manifest).map_err(|e| invalid(e.to_string()))?,
    )?;
    progress("Publishing application");
    if output.exists() {
        return Err(invalid("output was created by another build").into());
    }
    fs::rename(&stage, &output)?;
    guard.published = true;
    progress("Build complete");
    Ok(PackageReport {
        executable: output.join(exe),
        manifest: output.join("hruit-package.json"),
        resources: Some(output.join("resources.hra")),
        output_dir: output,
        resource_count,
    })
}
struct Staging {
    path: PathBuf,
    published: bool,
}
impl Drop for Staging {
    fn drop(&mut self) {
        if !self.published {
            let _ = fs::remove_dir_all(&self.path);
        }
    }
}
fn add_asset(
    archive: &mut HraPackage,
    names: &mut BTreeSet<String>,
    path: &Path,
    bytes: Vec<u8>,
    payload_bytes: &mut usize,
) -> Result<(), PackageError> {
    let name = path
        .to_str()
        .ok_or_else(|| invalid("resource paths must be UTF-8"))?
        .replace('\\', "/");
    let normalized: PathBuf = Path::new(&name)
        .components()
        .filter(|part| !matches!(part, std::path::Component::CurDir))
        .collect();
    let name = normalized.to_string_lossy().replace('\\', "/");
    if bytes.len() > 256 * 1024 * 1024
        || payload_bytes.saturating_add(bytes.len()) > 256 * 1024 * 1024
    {
        return Err(invalid("resource payload exceeds 256 MiB").into());
    }
    if !names.insert(name.to_lowercase()) {
        return Err(invalid(format!("duplicate resource: {name}")).into());
    }
    *payload_bytes += bytes.len();
    archive
        .add(&normalized, bytes)
        .map_err(|e| invalid(e.to_string()))?;
    Ok(())
}
fn collect_assets(
    root: &Path,
    current: &Path,
    archive: &mut HraPackage,
    names: &mut BTreeSet<String>,
    payload_bytes: &mut usize,
) -> Result<(), PackageError> {
    let mut entries = fs::read_dir(current)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            return Err(invalid(format!(
                "asset symlinks are not packaged: {}",
                path.display()
            ))
            .into());
        }
        if kind.is_dir() {
            collect_assets(root, &path, archive, names, payload_bytes)?;
        } else if kind.is_file() {
            if entry.metadata()?.len() > 256 * 1024 * 1024 {
                return Err(invalid("asset exceeds 256 MiB").into());
            }
            add_asset(
                archive,
                names,
                path.strip_prefix(root)
                    .map_err(|e| invalid(e.to_string()))?,
                fs::read(&path)?,
                payload_bytes,
            )?;
        }
    }
    Ok(())
}
