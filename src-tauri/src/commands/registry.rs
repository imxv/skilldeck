use crate::models::Registry;
use crate::AppState;

#[tauri::command]
pub fn load_registry(state: tauri::State<'_, AppState>) -> Result<Registry, String> {
    let registry = state.registry.lock().map_err(|_| "lock poisoned")?;
    Ok(registry.clone())
}
