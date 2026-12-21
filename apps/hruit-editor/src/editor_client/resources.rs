//! Cached filesystem browser. Refreshes only on explicit navigation/refresh.
use super::icons::{self, Icon};
use hruit::egui;
use std::path::{Path, PathBuf};

pub struct Browser {
    root: PathBuf,
    current: PathBuf,
    root_dirs: Vec<PathBuf>,
    picker: Option<std::sync::mpsc::Receiver<Result<Option<PathBuf>, String>>>,
    entries: Vec<(PathBuf, bool)>,
    selected: Option<PathBuf>,
    filter: String,
    error: Option<String>,
    assets_exist: bool,
}
impl Default for Browser {
    fn default() -> Self {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let root = hruit::build::project_root(&cwd)
            .or_else(|_| hruit::build::project_root(env!("CARGO_MANIFEST_DIR")))
            .unwrap_or_else(|_| {
                std::env::current_exe()
                    .ok()
                    .and_then(|p| p.parent().map(Path::to_path_buf))
                    .unwrap_or(cwd)
            });
        let mut browser = Self {
            current: root.clone(),
            root_dirs: vec![],
            picker: None,
            root,
            entries: vec![],
            selected: None,
            filter: String::new(),
            error: None,
            assets_exist: false,
        };
        browser.refresh();
        browser
    }
}
impl Browser {
    pub fn project_root(&self) -> &Path {
        &self.root
    }
    fn refresh(&mut self) {
        self.root_dirs = std::fs::read_dir(&self.root)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| {
                path.is_dir()
                    && !matches!(
                        path.file_name().and_then(|n| n.to_str()),
                        Some("target" | ".git")
                    )
            })
            .collect();
        self.root_dirs.sort();
        self.assets_exist = self.root.join("assets").is_dir();
        self.entries.clear();
        self.selected = None;
        match std::fs::read_dir(&self.current) {
            Ok(entries) => {
                self.error = None;
                for entry in entries {
                    match entry {
                        Ok(entry) => {
                            let path = entry.path();
                            self.entries.push((path.clone(), path.is_dir()));
                        }
                        Err(error) => {
                            self.error = Some(error.to_string());
                        }
                    }
                }
                self.entries.sort_by(|a, b| {
                    b.1.cmp(&a.1)
                        .then_with(|| a.0.file_name().cmp(&b.0.file_name()))
                });
            }
            Err(error) => self.error = Some(error.to_string()),
        }
    }
    pub fn open_source(&mut self) {
        let source = if self.root.join("src").is_dir() {
            self.root.join("src")
        } else {
            self.root.join("crates/hruit/src")
        };
        self.navigate(source);
    }
    pub fn open_assets(&mut self) {
        self.navigate(self.root.join("assets"));
    }
    fn navigate(&mut self, path: PathBuf) {
        match (self.root.canonicalize(), path.canonicalize()) {
            (Ok(root), Ok(path)) if path.starts_with(&root) && path.is_dir() => {
                self.root = root;
                self.current = path;
                self.filter.clear();
                self.refresh();
            }
            _ => self.error = Some("Choose an existing folder inside the current project".into()),
        }
    }
    fn reveal(&mut self, path: PathBuf) {
        self.error = reveal(&path).err().map(|error| error.to_string());
    }
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        if let Some(result) = self.picker.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.picker = None;
            match result {
                Ok(Some(path)) => self.navigate(path),
                Ok(None) => {}
                Err(error) => self.error = Some(error),
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 2.;
            ui.strong(self.root.file_name().unwrap_or_default().to_string_lossy());
            if icons::compact(ui, Icon::Folder, "Project root", self.current == self.root).clicked()
            {
                self.navigate(self.root.clone());
            }
            if ui
                .add_enabled_ui(self.current != self.root, |ui| {
                    icons::compact(ui, Icon::Up, "Parent folder", false)
                })
                .inner
                .clicked()
            {
                if let Some(parent) = self.current.parent() {
                    self.navigate(parent.to_path_buf());
                }
            }
            if ui
                .add_enabled_ui(self.picker.is_none(), |ui| {
                    icons::compact(ui, Icon::Reveal, "Browse current project (Windows)", false)
                })
                .inner
                .clicked()
            {
                let (tx, rx) = std::sync::mpsc::channel();
                self.picker = Some(rx);
                let initial = self.current.clone();
                std::thread::spawn(move || {
                    let _ = tx.send(super::platform::pick_folder(&initial));
                });
            }
            if icons::compact(ui, Icon::Source, "Source folder", false).clicked() {
                self.open_source();
            }
            if icons::compact(ui, Icon::Cube, "Assets folder", false).clicked() {
                self.open_assets();
            }
            if icons::compact(ui, Icon::Refresh, "Refresh files", false).clicked() {
                self.refresh();
            }
            if ui
                .add_enabled_ui(self.selected.is_some(), |ui| {
                    icons::compact(ui, Icon::Reveal, "Show selected file in Explorer", false)
                })
                .inner
                .clicked()
            {
                if let Some(path) = self.selected.clone() {
                    self.reveal(path);
                }
            }
            if !self.assets_exist
                && icons::compact(ui, Icon::NewFolder, "Create assets folder", false).clicked()
            {
                match std::fs::create_dir(self.root.join("assets")) {
                    Ok(()) => self.refresh(),
                    Err(e) => self.error = Some(e.to_string()),
                }
            }
            ui.add(
                egui::TextEdit::singleline(&mut self.filter)
                    .hint_text("Filter files...")
                    .desired_width(140.),
            );
        });
        let relative = self
            .current
            .strip_prefix(&self.root)
            .unwrap_or(&self.current);
        ui.small(if relative.as_os_str().is_empty() {
            "Project".to_string()
        } else {
            format!("Project / {}", relative.display())
        });
        if let Some(error) = &self.error {
            ui.colored_label(egui::Color32::LIGHT_RED, error);
        }
        let mut folder = None;
        egui::SidePanel::left("project_folder_tree")
            .resizable(true)
            .default_width(165.)
            .width_range(110.0..=260.0)
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("project_tree_scroll")
                    .show(ui, |ui| {
                        hruit::gui::panels::panel_header(ui, "Folders", Some(self.root_dirs.len()));
                        if icons::entry(ui, Icon::Folder, "Project", self.current == self.root)
                            .clicked()
                        {
                            folder = Some(self.root.clone());
                        }
                        for path in &self.root_dirs {
                            if icons::entry(
                                ui,
                                Icon::Folder,
                                &path.file_name().unwrap_or_default().to_string_lossy(),
                                self.current == *path,
                            )
                            .clicked()
                            {
                                folder = Some(path.clone());
                            }
                        }
                    });
            });
        if let Some(path) = folder {
            self.navigate(path);
        }
        egui::CentralPanel::default().show_inside(ui, |ui| {
            let filter = self.filter.to_lowercase();
            let entries: Vec<_> = self
                .entries
                .iter()
                .filter(|(path, _)| {
                    path.file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_lowercase()
                        .contains(&filter)
                })
                .collect();
            let mut navigate = None;
            egui::ScrollArea::vertical()
                .id_salt("asset_files")
                .show_rows(ui, 22., entries.len(), |ui, range| {
                    for index in range {
                        let (path, is_dir) = entries[index];
                        let name = path.file_name().unwrap_or_default().to_string_lossy();
                        let response = icons::entry(
                            ui,
                            if *is_dir { Icon::Folder } else { Icon::File },
                            &name,
                            self.selected.as_ref() == Some(path),
                        )
                        .on_hover_text(path.display().to_string());
                        if response.clicked() {
                            self.selected = Some(path.clone());
                        }
                        if response.double_clicked() && *is_dir {
                            navigate = Some(path.clone());
                        }
                    }
                });
            if let Some(path) = navigate {
                self.navigate(path);
            }
        });
    }
}

pub(super) fn reveal(path: &Path) -> std::io::Result<()> {
    let path = path.canonicalize()?;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut command = std::process::Command::new("explorer.exe");
        if path.is_file() {
            command.arg("/select,");
        }
        command.arg(path).creation_flags(0x08000000).spawn()?;
    }
    #[cfg(not(windows))]
    {
        let folder = if path.is_dir() {
            path.as_path()
        } else {
            path.parent().unwrap_or(&path)
        };
        std::process::Command::new(if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        })
        .arg(folder)
        .spawn()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn browsing_keeps_the_current_project_root() {
        let mut browser = Browser::default();
        let root = browser.root.canonicalize().unwrap();
        browser.open_source();
        assert_eq!(browser.current, root.join("crates/hruit/src"));
        let current = browser.current.clone();
        browser.navigate(root.parent().unwrap().to_path_buf());
        assert_eq!(browser.current, current);
        assert_eq!(browser.root, root);
        assert!(browser.error.is_some());
    }
}
