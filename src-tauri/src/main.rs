#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;

/* مجلد التنزيلات الحقيقي على الجهاز — بيظهر للمستخدم بعد التصدير */
#[tauri::command]
fn download_dir(app: tauri::AppHandle) -> Result<String, String> {
    app.path()
        .download_dir()
        .map(|p| p.to_string_lossy().to_string())
        .map_err(|e| e.to_string())
}

/* فتح المجلد في مستكشف الملفات */
#[tauri::command]
fn open_folder(path: String) -> Result<(), String> {
    #[cfg(windows)]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    #[cfg(not(windows))]
    {
        let _ = path;
    }
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![download_dir, open_folder])
        .run(tauri::generate_context!())
        .expect("error while running booklet designer");
}
