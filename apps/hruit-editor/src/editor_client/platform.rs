//! Windows-owned folder picker and system typography, with portable fallback.
use std::path::{Path, PathBuf};

pub fn install_system_font(ctx: &hruit::egui::Context) {
    #[cfg(windows)]
    {
        if let Some(root) = std::env::var_os("WINDIR") {
            if let Ok(bytes) = std::fs::read(PathBuf::from(root).join("Fonts/segoeui.ttf")) {
                let mut fonts = hruit::egui::FontDefinitions::default();
                fonts.font_data.insert(
                    "windows_ui".into(),
                    std::sync::Arc::new(hruit::egui::FontData::from_owned(bytes)),
                );
                fonts
                    .families
                    .entry(hruit::egui::FontFamily::Proportional)
                    .or_default()
                    .insert(0, "windows_ui".into());
                ctx.set_fonts(fonts);
            }
        }
    }
    let _ = ctx;
}

#[cfg(windows)]
pub fn pick_folder(initial: &Path) -> Result<Option<PathBuf>, String> {
    use windows::{
        core::{HSTRING, PCWSTR},
        Win32::{
            Foundation::{ERROR_CANCELLED, HWND},
            System::Com::{
                CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
            },
            UI::Shell::{
                FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName,
                FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
            },
        },
    };
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe {
                CoUninitialize();
            }
        }
    }
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED)
            .ok()
            .map_err(|e| e.to_string())?;
        let _apartment = Apartment;
        let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| e.to_string())?;
        dialog
            .SetOptions(FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)
            .map_err(|e| e.to_string())?;
        dialog
            .SetTitle(&HSTRING::from("Hruit - browse current project"))
            .map_err(|e| e.to_string())?;
        let initial = HSTRING::from(initial.as_os_str());
        if let Ok(item) =
            SHCreateItemFromParsingName::<_, _, IShellItem>(PCWSTR(initial.as_ptr()), None)
        {
            let _ = dialog.SetFolder(&item);
        }
        if let Err(error) = dialog.Show(HWND::default()) {
            if error.code() == windows::core::HRESULT::from_win32(ERROR_CANCELLED.0) {
                return Ok(None);
            }
            return Err(error.to_string());
        }
        let item = dialog.GetResult().map_err(|e| e.to_string())?;
        let text = item
            .GetDisplayName(SIGDN_FILESYSPATH)
            .map_err(|e| e.to_string())?;
        use std::os::windows::ffi::OsStringExt;
        let path = PathBuf::from(std::ffi::OsString::from_wide(text.as_wide()));
        CoTaskMemFree(Some(text.0.cast()));
        Ok(Some(path))
    }
}
#[cfg(not(windows))]
pub fn pick_folder(_: &Path) -> Result<Option<PathBuf>, String> {
    Err("Folder picker is available on Windows".into())
}
