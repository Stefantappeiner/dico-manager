// Verhindert ein zusätzliches Konsolenfenster unter Windows (Release)
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::Path;

/// Speichert die aktuelle Druckansicht als PDF (A4/Querformat laut @page, ohne Druckdialog).
/// Nutzt intern Chromium „Page.printToPDF“ von WebView2.
#[tauri::command]
async fn save_pdf(window: tauri::WebviewWindow, path: String) -> Result<(), String> {
    if let Some(d) = Path::new(&path).parent() {
        std::fs::create_dir_all(d).map_err(|e| format!("Ordner konnte nicht angelegt werden: {e}"))?;
    }
    let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
    #[cfg(windows)]
    {
        let p = path.clone();
        let tx2 = tx.clone();
        window
            .with_webview(move |wv| {
                if let Err(e) = unsafe { pdf_windows(wv, p.clone(), tx2.clone()) } {
                    let _ = tx2.send(Err(e));
                }
            })
            .map_err(|e| format!("PDF: {e}"))?;
    }
    #[cfg(not(windows))]
    {
        let _ = &window;
        let _ = tx.send(Err("PDF-Speichern gibt es nur unter Windows".into()));
    }
    tauri::async_runtime::spawn_blocking(move || {
        rx.recv_timeout(std::time::Duration::from_secs(90)).unwrap_or(Err("PDF: Zeitüberschreitung".into()))
    })
    .await
    .map_err(|e| format!("PDF: {e}"))?
}

#[cfg(windows)]
unsafe fn pdf_windows(
    wv: tauri::webview::PlatformWebview,
    path: String,
    tx: std::sync::mpsc::Sender<Result<(), String>>,
) -> Result<(), String> {
    use webview2_com::CallDevToolsProtocolMethodCompletedHandler;
    use windows::core::HSTRING;
    let core = wv.controller().CoreWebView2().map_err(|e| format!("PDF: {}", e.message()))?;
    let handler = CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move |hr, json: String| {
        let res = (|| -> Result<(), String> {
            hr.map_err(|e| format!("PDF: {}", e.message()))?;
            let v: serde_json::Value = serde_json::from_str(&json).map_err(|e| format!("PDF: {e}"))?;
            let data = v.get("data").and_then(|d| d.as_str()).ok_or("PDF: keine Daten")?;
            use base64::Engine;
            let bytes = base64::engine::general_purpose::STANDARD.decode(data).map_err(|e| format!("PDF: {e}"))?;
            std::fs::write(&path, bytes).map_err(|e| format!("PDF konnte nicht gespeichert werden (Datei geöffnet?): {e}"))
        })();
        let _ = tx.send(res);
        Ok(())
    }));
    core.CallDevToolsProtocolMethod(
        &HSTRING::from("Page.printToPDF"),
        &HSTRING::from(r#"{"printBackground":true,"preferCSSPageSize":true}"#),
        &handler,
    )
    .map_err(|e| format!("PDF: {}", e.message()))
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![save_pdf])
        .run(tauri::generate_context!())
        .expect("Fehler beim Starten von DiCo Manager");
}
