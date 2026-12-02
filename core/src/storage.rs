use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::fs;

/// Ayarlar ve favoriler uygulamanın veri klasöründe tutulur.
/// WebView origin'i (rastgele port) değişse de veriler korunur.
#[derive(Clone, Debug)]
pub struct Storage {
    pub path: PathBuf,
}

fn default_data() -> Value {
    json!({
        "settings": { "theme": "system", "bist": 30, "tcmb": 60, "spread": 5 },
        "favorites": []
    })
}

impl Storage {
    pub fn new(dir: PathBuf) -> Self {
        Self { path: dir.join("user-data.json") }
    }

    pub async fn load(&self) -> Value {
        match fs::read_to_string(&self.path).await {
            Ok(text) => serde_json::from_str::<Value>(&text).unwrap_or_else(|_| default_data()),
            Err(_) => default_data(),
        }
    }

    pub async fn save(&self, value: &Value) -> std::io::Result<()> {
        if let Some(parent) = self.path.parent() {
            fs::create_dir_all(parent).await?;
        }
        let tmp = self.path.with_extension("tmp");
        let body = serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".to_string());
        fs::write(&tmp, body).await?;
        fs::rename(&tmp, &self.path).await
    }

    fn cache_dir(&self) -> PathBuf {
        self.path.parent().unwrap_or_else(|| std::path::Path::new(".")).join("cache")
    }

    fn cache_path(&self, name: &str) -> PathBuf {
        self.cache_dir().join(format!("{name}.json"))
    }

    /// Son başarılı veriyi damgasıyla birlikte diske yazar.
    pub async fn save_cache(&self, name: &str, data: &Value) -> std::io::Result<()> {
        fs::create_dir_all(self.cache_dir()).await?;
        let wrapper = json!({
            "at": chrono::Utc::now().to_rfc3339(),
            "data": data,
        });
        let path = self.cache_path(name);
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_string(&wrapper).unwrap_or_default()).await?;
        fs::rename(&tmp, path).await
    }

    /// Diskdeki son veriyi okur ({ at, data } biçiminde).
    pub async fn load_cache(&self, name: &str) -> Option<Value> {
        let text = fs::read_to_string(self.cache_path(name)).await.ok()?;
        serde_json::from_str::<Value>(&text).ok()
    }

    /// Portföy verisini diske kaydeder.
    pub async fn save_portfolio(&self, portfolio: &HashMap<String, Value>) -> std::io::Result<()> {
        fs::create_dir_all(self.cache_dir()).await?;
        let wrapper = json!({
            "at": chrono::Utc::now().to_rfc3339(),
            "data": portfolio,
        });
        let path = self.cache_path("portfolio");
        let tmp = path.with_extension("tmp");
        fs::write(&tmp, serde_json::to_string(&wrapper).unwrap_or_default()).await?;
        fs::rename(&tmp, path).await
    }

    /// Cache'dan portföyi okur.
    pub async fn load_portfolio(&self) -> Option<HashMap<String, Value>> {
        let text = fs::read_to_string(self.cache_path("portfolio")).await.ok()?;
        let v = serde_json::from_str::<Value>(&text).ok()?;
        let data = v["data"].as_object()?.clone();
        Some(
            data.into_iter()
                .map(|(k, v)| (k, v))
                .collect()
        )
    }

    /// Portföye yeni bir girdi ekler (ya da mevcut'u günceller).
    pub async fn update_portfolio_entry(&self, code: String, buy_price: f64, quantity: f64, bought_at: String) -> std::io::Result<()> {
        let mut portfolio = self.load_portfolio().await.unwrap_or_default();
        let entry = json!({
            "buy_price": buy_price,
            "quantity": quantity,
            "bought_at": bought_at
        });
        portfolio.insert(code.trim().to_uppercase(), entry);
        self.save_portfolio(&portfolio).await
    }

    /// Portföydan bir kodu kaldırır.
    pub async fn remove_portfolio_entry(&self, code: String) -> std::io::Result<()> {
        let mut portfolio = self.load_portfolio().await.unwrap_or_default();
        portfolio.remove(&code.trim().to_uppercase());
        self.save_portfolio(&portfolio).await
    }

    /// Her pozisyonu güncel fiyatla değerler. Güncel fiyat yoksa alış fiyatına
    /// düşer ve `priced: false` döner (kâr/zarar 0 kalır).
    pub async fn portfolio_positions(&self, current_prices: &HashMap<String, f64>) -> Vec<Value> {
        let portfolio = self.load_portfolio().await.unwrap_or_default();
        let mut positions: Vec<Value> = portfolio.iter().map(|(code, entry)| {
            let buy_price = entry.get("buy_price").and_then(Value::as_f64).unwrap_or(0.0);
            let quantity = entry.get("quantity").and_then(Value::as_f64).unwrap_or(0.0);
            let bought_at = entry.get("bought_at").and_then(Value::as_str).unwrap_or("").to_string();
            let live = current_prices.get(code).copied()
                .filter(|p| p.is_finite() && *p > 0.0);
            let price = live.unwrap_or(buy_price);
            let cost = buy_price * quantity;
            let value = price * quantity;
            let profit = value - cost;
            json!({
                "code": code,
                "buyPrice": buy_price,
                "quantity": quantity,
                "boughtAt": bought_at,
                "price": price,
                "value": value,
                "cost": cost,
                "profit": profit,
                "profitPct": if cost > 0.0 { profit / cost * 100.0 } else { 0.0 },
                "priced": live.is_some(),
            })
        }).collect();
        positions.sort_by(|a, b| a["code"].as_str().unwrap_or("").cmp(b["code"].as_str().unwrap_or("")));
        positions
    }

    /// Toplam değer, maliyet ve kâr/zarar; arayüzün tek seferde ihtiyaç duyduğu özet.
    pub async fn portfolio_summary(&self, current_prices: &HashMap<String, f64>) -> Value {
        let positions = self.portfolio_positions(current_prices).await;
        let sum = |key: &str| -> f64 {
            positions.iter().filter_map(|p| p[key].as_f64()).sum()
        };
        let value = sum("value");
        let cost = sum("cost");
        let profit = value - cost;
        json!({
            "value": value,
            "cost": cost,
            "profit": profit,
            "profitPct": if cost > 0.0 { profit / cost * 100.0 } else { 0.0 },
            "count": positions.len(),
            "positions": positions,
        })
    }

    /// Portföy toplam değerini güncel fiyatlarla hesaplar.
    pub async fn portfolio_value(&self, current_prices: &HashMap<String, f64>) -> f64 {
        self.portfolio_summary(current_prices).await["value"].as_f64().unwrap_or(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::AppState;

    fn tmp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "finans-core-test-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()
        ));
        let _ = std::fs::create_dir_all(&dir);
        dir
    }

    #[tokio::test]
    async fn saves_and_loads_user_data() {
        let dir = tmp_dir("user");
        let storage = Storage::new(dir.clone());
        let defaults = storage.load().await;
        assert_eq!(defaults["settings"]["theme"], "system");
        assert_eq!(defaults["favorites"], serde_json::json!([]));

        let data = json!({"settings": {"theme": "dark", "spread": 7}, "favorites": [{"id": "bist:THYAO"}]});
        storage.save(&data).await.unwrap();
        assert_eq!(storage.load().await, data);

        fs::write(&storage.path, "bozuk json").await.unwrap();
        assert_eq!(storage.load().await["settings"]["theme"], "system");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn cache_roundtrip_has_timestamp() {
        let dir = tmp_dir("cache");
        let storage = Storage::new(dir.clone());
        assert!(storage.load_cache("bist").await.is_none());
        storage.save_cache("bist", &json!({"count": 2, "items": []})).await.unwrap();
        let cached = storage.load_cache("bist").await.unwrap();
        assert!(cached["at"].as_str().is_some());
        assert_eq!(cached["data"]["count"], 2);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn portfolio_uses_current_price_and_reports_profit() {
        let dir = tmp_dir("portfolio");
        let storage = Storage::new(dir.clone());
        storage.update_portfolio_entry("thyao".into(), 100.0, 2.0, "2026-12-01".into()).await.unwrap();
        storage.update_portfolio_entry("BTC".into(), 10.0, 3.0, "2026-12-01".into()).await.unwrap();
        let prices = HashMap::from([("THYAO".to_string(), 150.0), ("BTC".to_string(), 12.0)]);

        let summary = storage.portfolio_summary(&prices).await;
        assert_eq!(summary["count"], 2);
        assert_eq!(summary["value"], 336.0);
        assert_eq!(summary["cost"], 230.0);
        assert_eq!(summary["profit"], 106.0);
        assert_eq!(storage.portfolio_value(&prices).await, 336.0);
        let positions = summary["positions"].as_array().unwrap();
        assert_eq!(positions[0]["code"], "BTC");
        assert_eq!(positions[0]["profit"], 6.0);
        assert_eq!(positions[1]["profitPct"], 50.0);

        storage.remove_portfolio_entry("BTC".into()).await.unwrap();
        assert_eq!(storage.portfolio_value(&prices).await, 300.0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn portfolio_missing_price_falls_back_to_buy_price() {
        let dir = tmp_dir("portfolio-fallback");
        let storage = Storage::new(dir.clone());
        storage.update_portfolio_entry("USD".into(), 40.0, 5.0, "2026-12-01".into()).await.unwrap();
        let summary = storage.portfolio_summary(&HashMap::new()).await;
        assert_eq!(summary["value"], 200.0);
        assert_eq!(summary["cost"], 200.0);
        assert_eq!(summary["profit"], 0.0);
        assert_eq!(summary["positions"][0]["priced"], false);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[tokio::test]
    async fn restore_cache_marks_source_as_cached() {
        let dir = tmp_dir("restore");
        let storage = Storage::new(dir.clone());
        storage.save_cache("kripto", &json!({
            "count": 1, "items": [{"code": "BTC"}], "fetchedAt": "2026-11-27T10:00:00Z"
        })).await.unwrap();
        let state = AppState::new(storage);
        state.restore_cache().await;
        assert_eq!(state.kripto.read().await["items"][0]["code"], "BTC");
        let health = state.health_snapshot().await;
        let kripto = health.get("kripto").unwrap();
        assert!(kripto.ok && kripto.from_cache);
        assert!(kripto.last_data_at.is_some());
        let _ = std::fs::remove_dir_all(dir);
    }
}