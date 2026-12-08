use base64::Engine;
use tauri_plugin_dialog::DialogExt;

/// Show a native Save dialog and write the given (base64-encoded) PDF bytes.
/// Returns the saved path, or `None` if the user cancelled.
#[tauri::command]
fn save_pdf(app: tauri::AppHandle, default_name: String, data_b64: String) -> Result<Option<String>, String> {
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data_b64.as_bytes())
        .map_err(|e| format!("decode: {e}"))?;

    let picked = app
        .dialog()
        .file()
        .set_file_name(&default_name)
        .add_filter("PDF document", &["pdf"])
        .blocking_save_file();

    match picked {
        Some(fp) => {
            let path = fp.into_path().map_err(|e| e.to_string())?;
            std::fs::write(&path, &bytes).map_err(|e| format!("write: {e}"))?;
            Ok(Some(path.to_string_lossy().to_string()))
        }
        None => Ok(None),
    }
}

/// Show a native Open dialog and return the chosen PDF as (filename, base64 bytes).
/// Returns `None` if the user cancelled.
#[tauri::command]
fn open_pdf(app: tauri::AppHandle) -> Result<Option<(String, String)>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("PDF document", &["pdf"])
        .blocking_pick_file();

    match picked {
        Some(fp) => {
            let path = fp.into_path().map_err(|e| e.to_string())?;
            let bytes = std::fs::read(&path).map_err(|e| format!("read: {e}"))?;
            let name = path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "document.pdf".to_string());
            let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
            Ok(Some((name, b64)))
        }
        None => Ok(None),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![save_pdf, open_pdf])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
