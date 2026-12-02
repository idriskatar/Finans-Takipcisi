use finans_core::{history::HistoryStore, sources, state::AppState, storage::Storage};
use serde_json::{json, Value};
use std::collections::HashMap;
use tauri::Manager;
use tauri_plugin_opener::OpenerExt;

const RELEASES_API: &str = "https://api.github.com/repos/idriskatar/Finans-Takipcisi/releases/latest";

#[tauri::command]
fn snapshot(state: tauri::State<'_, AppState>) -> Value {
    let health = tauri::async_runtime::block_on(state.health_snapshot());
    json!({
        "prices": tauri::async_runtime::block_on(async { state.prices.read().await.clone() }),
        "tcmb": tauri::async_runtime::block_on(async { state.tcmb.read().await.clone() }),
        "bist": tauri::async_runtime::block_on(async { state.bist.read().await.clone() }),
        "kripto": tauri::async_runtime::block_on(async { state.kripto.read().await.clone() }),
        "health": health,
    })
}

#[tauri::command]
fn get_user_data(state: tauri::State<'_, AppState>) -> Value {
    tauri::async_runtime::block_on(state.storage.load())
}

#[tauri::command]
fn save_user_data(state: tauri::State<'_, AppState>, body: Value) -> Result<(), String> {
    tauri::async_runtime::block_on(state.storage.save(&body)).map_err(|e| e.to_string())
}

/// GitHub Releases üzerinden yeni sürüm kontrolü (Play Store kullanılmaz).
#[tauri::command]
async fn check_update() -> Value {
    let client = match reqwest::Client::builder()
        .user_agent("Finans-Takipcisi-Updater")
        .build()
    {
        Ok(c) => c,
        Err(_) => return json!({ "available": false }),
    };
    let release: Value = match client.get(RELEASES_API).send().await {
        Ok(r) if r.status().is_success() => match r.json().await {
            Ok(v) => v,
            Err(_) => return json!({ "available": false }),
        },
        _ => return json!({ "available": false }),
    };

    let tag = release["tag_name"].as_str().unwrap_or("").trim_start_matches('v');
    let current = env!("CARGO_PKG_VERSION");
    let parse = |s: &str| -> Vec<u64> {
        s.split('.').map(|x| x.parse::<u64>().unwrap_or(0)).collect()
    };
    let newer = parse(tag) > parse(current);
    let apk = release["assets"].as_array().and_then(|a| {
        a.iter().find(|x| {
            x["name"].as_str().map(|n| n.to_lowercase().ends_with(".apk")).unwrap_or(false)
        })
    });

    json!({
        "available": newer && apk.is_some(),
        "version": tag,
        "current": current,
        "notes": release["body"].as_str().unwrap_or(""),
        "url": apk.and_then(|a| a["browser_download_url"].as_str()).unwrap_or(""),
    })
}

/// Geçmiş fiyat serisi (grafikler/portföy için).
#[tauri::command]
async fn history(
    state: tauri::State<'_, AppState>,
    source: String,
    range: Option<String>,
    code: Option<String>,
) -> Result<Value, String> {
    let store = HistoryStore::from_storage(&state.storage);
    let mut value = store.read(&source, range.as_deref().unwrap_or("24h")).await;
    if let Some(code) = code {
        if let Some(items) = value["items"].as_array_mut() {
            for record in items.iter_mut() {
                if let Some(inner) = record["items"].as_array_mut() {
                    inner.retain(|x| x["code"] == code || x["symbol"] == code);
                }
            }
            items.retain(|record| {
                record["code"] == code
                    || record["symbol"] == code
                    || record["items"].as_array().is_some_and(|a| !a.is_empty())
            });
            value["count"] = json!(items.len());
        }
    }
    Ok(value)
}

/// APK bağlantısını sistem tarayıcısında açar (kullanıcı indirip kurar).
#[tauri::command]
fn open_url(app: tauri::AppHandle, url: String) -> Result<(), String> {
    app.opener().open_url(&url, None::<&str>).map_err(|e| e.to_string())
}

#[tauri::command]
fn portfolio_load(state: tauri::State<'_, AppState>) -> Result<Value, String> {
    let portfolio = tauri::async_runtime::block_on(state.storage.load_portfolio()).unwrap_or_default();
    Ok(serde_json::to_value(portfolio).unwrap_or_default())
}

#[tauri::command]
fn portfolio_add(state: tauri::State<'_, AppState>, code: String, buy_price: f64, quantity: f64, bought_at: String) -> Result<(), String> {
    let result = tauri::async_runtime::block_on(state.storage.update_portfolio_entry(code, buy_price, quantity, bought_at));
    result.map_err(|e| e.to_string())
}

#[tauri::command]
fn portfolio_remove(state: tauri::State<'_, AppState>, code: String) -> Result<(), String> {
    let result = tauri::async_runtime::block_on(state.storage.remove_portfolio_entry(code));
    result.map_err(|e| e.to_string())
}

#[tauri::command]
async fn portfolio_value(state: tauri::State<'_, AppState>, current_prices: HashMap<String, f64>) -> Result<Value, String> {
    let value = tauri::async_runtime::block_on(state.storage.portfolio_value(&current_prices));
    Ok(json!({ "value": value }))
}

/// Güncel fiyatlarla portföy özeti (değer, maliyet, kâr/zarar ve pozisyonlar).
#[tauri::command]
async fn portfolio_summary(state: tauri::State<'_, AppState>) -> Result<Value, String> {
    let prices = state.current_prices().await;
    Ok(state.storage.portfolio_summary(&prices).await)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let state = AppState::new(Storage::new(data_dir));
            tauri::async_runtime::block_on(state.restore_cache());
            app.manage(state.clone());
            tauri::async_runtime::spawn(async move { sources::start_all(state).await });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            snapshot,
            get_user_data,
            save_user_data,
            history,
            check_update,
            open_url,
            portfolio_load,
            portfolio_add,
            portfolio_remove,
            portfolio_value,
            portfolio_summary
        ])
        .run(tauri::generate_context!())
        .expect("mobil uygulama başlatılamadı");
}