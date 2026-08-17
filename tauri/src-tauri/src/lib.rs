use tauri::{WebviewUrl, WebviewWindowBuilder};

// Compile-time, kein Laufzeit-Schalter (Auflage S2, gleicher Grund wie in
// apps/desktop/src-tauri/src/main.rs): eine App mit der falschen Origin darin
// waere still kaputt, und ein Schalter im Store-Artefakt liesse sich nicht
// zurueckrufen.
#[cfg(feature = "prod")]
const DEFAULT_ORIGIN: &str = "https://app.vectoryon.com";
#[cfg(not(feature = "prod"))]
const DEFAULT_ORIGIN: &str = "https://app.lexj.ch";

#[cfg(feature = "prod")]
const ALLOWED_HOSTS: &[&str] = &["app.vectoryon.com", "login.microsoftonline.com"];
#[cfg(not(feature = "prod"))]
const ALLOWED_HOSTS: &[&str] = &["app.lexj.ch", "login.microsoftonline.com"];

fn host_allowed(url: &tauri::Url) -> bool {
    url.host_str()
        .map(|h| {
            ALLOWED_HOSTS
                .iter()
                .any(|a| h == *a || h.ends_with(&format!(".{a}")))
        })
        .unwrap_or(false)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_haptics::init())
        .plugin(tauri_plugin_share::init())
        .plugin(tauri_plugin_biometric::init())
        .plugin(tauri_plugin_deep_link::init())
        .setup(|app| {
            let url: tauri::Url = DEFAULT_ORIGIN.parse().expect("valid origin");
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
                .title("Vectoryon")
                .on_navigation(|url| {
                    let ok = host_allowed(url);
                    if !ok {
                        eprintln!("[nav] blocked: {url}");
                    }
                    ok
                })
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
