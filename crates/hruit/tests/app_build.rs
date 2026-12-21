use hruit::{
    build::{BuildOptions, BuildSystem, BuildTarget},
    package::{package_app, AppBuildOptions},
    player::{PlayerScene, ResourceBundle, STARTUP_SCENE},
};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};
struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "hruit-build-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(path.join(".cargo")).unwrap();
        fs::create_dir_all(path.join("assets/nested")).unwrap();
        fs::write(path.join("Cargo.toml"),"[package]\nname='fixture-package'\nversion='0.1.0'\nedition='2021'\n[[bin]]\nname='fixture-player'\npath='main.rs'\n[workspace]\n").unwrap();
        fs::write(
            path.join(".cargo/config.toml"),
            "[build]\ntarget-dir='custom-artifacts'\n",
        )
        .unwrap();
        fs::write(path.join("main.rs"),r#"fn main(){let exe=std::env::current_exe().unwrap();assert!(exe.parent().unwrap().join("resources.hra").is_file());println!("app started");}"#).unwrap();
        fs::write(path.join("assets/nested/message.txt"), "resource contents").unwrap();
        Self(path)
    }
    fn options(&self) -> AppBuildOptions {
        AppBuildOptions {
            build: BuildOptions {
                offline: true,
                target: Some(BuildTarget::Bin("fixture-player".into())),
                ..Default::default()
            },
            output_dir: "dist/app".into(),
            assets_dir: None,
            runtime_files: vec![],
            generated_assets: vec![(
                STARTUP_SCENE.into(),
                PlayerScene::default().encode().unwrap(),
            )],
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn builds_the_actual_cargo_artifact_and_runs_from_another_directory() {
    let fixture = Fixture::new();
    let mut phases = Vec::new();
    let report = package_app(&fixture.0, &fixture.options(), |phase| {
        phases.push(phase.to_string())
    })
    .unwrap();
    assert_eq!(report.executable.file_stem().unwrap(), "fixture-player");
    assert_eq!(report.resource_count, 2);
    let bundle = ResourceBundle::open(report.resources.as_ref().unwrap()).unwrap();
    assert_eq!(
        bundle.get("nested/message.txt").unwrap(),
        b"resource contents"
    );
    assert_eq!(bundle.startup_scene().unwrap().objects.len(), 1);
    let manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(report.manifest).unwrap()).unwrap();
    assert_eq!(manifest["format"], 1);
    let output = Command::new(&report.executable)
        .current_dir(std::env::temp_dir())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("app started"));
    assert_eq!(phases.last().unwrap(), "Build complete");
    assert!(fixture.0.join("custom-artifacts").is_dir());
}
#[test]
fn failed_packaging_cleans_only_its_staging_and_preserves_existing_releases() {
    let fixture = Fixture::new();
    let mut options = fixture.options();
    options.runtime_files.push("missing.dll".into());
    assert!(package_app(&fixture.0, &options, |_| {}).is_err());
    assert!(!fixture.0.join("dist/app").exists());
    assert!(fs::read_dir(fixture.0.join("dist"))
        .unwrap()
        .next()
        .is_none());
    fs::create_dir_all(fixture.0.join("dist/app")).unwrap();
    fs::write(fixture.0.join("dist/app/keep.txt"), "previous release").unwrap();
    assert!(package_app(&fixture.0, &fixture.options(), |_| {}).is_err());
    assert_eq!(
        fs::read_to_string(fixture.0.join("dist/app/keep.txt")).unwrap(),
        "previous release"
    );
}
#[test]
fn cargo_failure_preserves_compiler_diagnostics() {
    let fixture = Fixture::new();
    fs::write(
        fixture.0.join("main.rs"),
        "fn main(){let _: u32 = \"wrong type\";}",
    )
    .unwrap();
    let error = BuildSystem::new(&fixture.0)
        .unwrap()
        .build(&fixture.options().build)
        .unwrap_err();
    assert!(error.to_string().contains("mismatched types"), "{error}");
}
#[test]
fn scene_validation_rejects_invalid_camera_and_transforms() {
    let mut scene = PlayerScene::default();
    scene.far = scene.near;
    assert!(scene.encode().is_err());
    let mut scene = PlayerScene::default();
    scene.objects[0][0] = -1.;
    assert!(scene.encode().is_err());
    let scene = PlayerScene::default();
    let encoded = scene.encode().unwrap();
    assert_eq!(
        PlayerScene::decode(&encoded).unwrap().objects,
        scene.objects
    );
}
