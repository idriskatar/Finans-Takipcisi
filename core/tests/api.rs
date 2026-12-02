//! axum uç noktalarının entegrasyon testleri (ağ kullanmadan).
use finans_core::{server::build_router, state::AppState, storage::Storage};
use serde_json::{json, Value};
use tower::ServiceExt;

fn tmp(tag: &str) -> Storage {
    let dir = std::env::temp_dir().join(format!(
        "finans-api-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()
    ));
    let _ = std::fs::create_dir_all(&dir);
    Storage::new(dir)
}

async fn get(app: &axum::Router, uri: &str) -> (u16, Value) {
    let res = app.clone().oneshot(
        axum::http::Request::builder().uri(uri).body(axum::body::Body::empty()).unwrap(),
    ).await.unwrap();
    let status = res.status().as_u16();
    let body = axum::body::to_bytes(res.into_body(), 1024 * 1024).await.unwrap();
    (status, serde_json::from_slice(&body).unwrap_or(Value::Null))
}

async fn send(app: &axum::Router, method: &str, uri: &str, body: Option<Value>) -> (u16, Value) {
    let mut builder = axum::http::Request::builder().method(method).uri(uri);
    let payload = match body {
        Some(v) => {
            builder = builder.header("content-type", "application/json");
            axum::body::Body::from(serde_json::to_string(&v).unwrap())
        }
        None => axum::body::Body::empty(),
    };
    let res = app.clone().oneshot(builder.body(payload).unwrap()).await.unwrap();
    let status = res.status().as_u16();
    let bytes = axum::body::to_bytes(res.into_body(), 1024 * 1024).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap_or(Value::Null))
}

#[tokio::test]
async fn portfolio_endpoints_value_with_live_prices() {
    let storage = tmp("portfolio");
    let state = AppState::new(storage.clone());
    state.set_bist(json!({"items": [{"code": "THYAO", "price": 280.0}]})).await;
    let app = build_router(state, "x");

    let (status, added) = send(&app, "POST", "/portfolio", Some(json!({
        "code": "thyao", "buyPrice": 250.0, "quantity": 2.0, "boughtAt": "2026-12-01"
    }))).await;
    assert_eq!(status, 200);
    assert_eq!(added["count"], 1);
    assert_eq!(added["positions"][0]["code"], "THYAO");
    assert_eq!(added["value"], 560.0);
    assert_eq!(added["profit"], 60.0);

    let (_, listed) = get(&app, "/portfolio").await;
    assert_eq!(listed["value"], 560.0);

    let (bad, _) = send(&app, "POST", "/portfolio", Some(json!({
        "code": "X", "buyPrice": 1.0, "quantity": 0.0
    }))).await;
    assert_eq!(bad, 400);

    let (status, removed) = send(&app, "DELETE", "/portfolio/THYAO", None).await;
    assert_eq!(status, 200);
    assert_eq!(removed["count"], 0);
    let _ = std::fs::remove_dir_all(storage.path.parent().unwrap());
}

#[tokio::test]
async fn health_prices_and_sources() {
    let storage = tmp("health");
    let state = AppState::new(storage.clone());
    state.apply_prices(vec![json!({
        "code": "ALTIN", "name": "Altın (gram)", "group": "altin",
        "buy": 100.0, "sell": 110.0, "spreadPct": 9.09, "updatedAt": "2026-11-30T10:00:00Z"
    })]).await;
    state.mark_source("harem", true, true, None).await;
    let app = build_router(state, "<html>test</html>");

    let (status, health) = get(&app, "/health").await;
    assert_eq!(status, 200);
    assert_eq!(health["count"], 1);
    assert_eq!(health["sources"]["harem"]["ok"], true);

    let (_, prices) = get(&app, "/prices").await;
    assert_eq!(prices[0]["code"], "ALTIN");
    let (status, one) = get(&app, "/prices/altin").await;
    assert_eq!(status, 200);
    assert_eq!(one["sell"], 110.0);
    let (status, _) = get(&app, "/prices/YOK").await;
    assert_eq!(status, 404);

    let (_, html) = get(&app, "/").await;
    assert_eq!(html, Value::Null); // HTML yanıtı JSON değil
    let _ = std::fs::remove_dir_all(storage.path.parent().unwrap());
}

#[tokio::test]
async fn source_endpoints_and_user_data() {
    let storage = tmp("sources");
    let state = AppState::new(storage.clone());
    state.set_tcmb(json!({"today": {"items": {"USD": {"buy": 41.2}}}})).await;
    state.set_bist(json!({"items": [{"code": "THYAO", "price": 280.0}], "indexQuote": {"price": 11000}})).await;
    state.set_kripto(json!({"items": [{"code": "BTC", "usd": 100000.0}]})).await;
    let app = build_router(state, "x");

    let (_, tcmb) = get(&app, "/tcmb").await;
    assert_eq!(tcmb["today"]["items"]["USD"]["buy"], 41.2);
    let (_, bist) = get(&app, "/bist").await;
    assert_eq!(bist["items"][0]["price"], 280.0);
    let (_, kripto) = get(&app, "/kripto").await;
    assert_eq!(kripto["items"][0]["code"], "BTC");

    let (_, data) = get(&app, "/user-data").await;
    assert_eq!(data["settings"]["theme"], "system");
    let _ = std::fs::remove_dir_all(storage.path.parent().unwrap());
}

#[tokio::test]
async fn history_endpoint_filters_and_ranges() {
    let storage = tmp("history");
    let state = AppState::new(storage.clone());
    let store = finans_core::history::HistoryStore::from_storage(&storage);
    let now = chrono::Utc::now().to_rfc3339();
    store.append("bist", &now, json!({"items": [{"code":"THYAO","price":280},{"code":"AKBNK","price":70}]})).await.unwrap();
    let app = build_router(state, "x");

    let (status, all) = get(&app, "/history?source=bist&range=24h").await;
    assert_eq!(status, 200);
    assert_eq!(all["count"], 1);
    let (_, one) = get(&app, "/history?source=bist&range=24h&code=THYAO").await;
    assert_eq!(one["count"], 1);
    assert_eq!(one["items"][0]["items"][0]["code"], "THYAO");
    let (_, empty) = get(&app, "/history?source=tcmb&range=24h").await;
    assert_eq!(empty["count"], 0);
    let _ = std::fs::remove_dir_all(storage.path.parent().unwrap());
}
