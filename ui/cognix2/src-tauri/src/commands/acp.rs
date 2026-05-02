use std::env;

use crate::services::acp::CognixServeProcess;

#[tauri::command]
pub async fn get_cognix_serve_url(app_handle: tauri::AppHandle) -> Result<String, String> {
    if let Ok(url) = env::var("COGNIX_SERVE_URL") {
        if !url.is_empty() {
            return Ok(url);
        }
    }
    let process = CognixServeProcess::get(app_handle).await?;
    Ok(process.ws_url())
}
