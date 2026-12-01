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

type PortfolioMap = HashMap<String, Value>;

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
    pub async fn save_portfolio(&self, portfolio: &PortfolioMap) -> std::io::Result<()> {
        let tmp = self.path.with_extension("tmp_portfolio");
        let body = serde_json::to_string_pretty(portfolio).unwrap_or_else(|_| "{}".to_string());
        fs::write(&tmp, body).await?;
        fs::rename(&tmp, &self.path).await
    }

    /// Diskten portföy verisini yükler.
    pub async fn load_portfolio(&self) -> Option<PortfolioMap> {
        let text = fs::read_to_string(&self.path).await.ok()?;
        serde_json::from_str::<PortfolioMap>(&text).ok()
    }

    /// Portföy girdisini günceller (code bazlı).
    pub async fn update_portfolio_entry(
        &mut self,
        code: String,
        buy_price: f64,
        quantity: f64,
        bought_at: String,
    ) -> std::io::Result<()> {
        let mut portfolio = match self.load_portfolio().await {
            Some(p) => p,
            None => HashMap::new(),
        };
        portfolio.insert(
            code.clone(),
            json!({
                "buy_price": buy_price,
                "quantity": quantity,
                "bought_at": bought_at,
            }),
        );
        self.save_portfolio(&portfolio).await
    }

    /// Portföyden girdiyi kaldırır.
    pub async fn remove_portfolio_entry(&mut self, code: String) -> std::io::Result<()> {
        let mut portfolio = match self.load_portfolio().await {
            Some(p) => p,
            None => HashMap::new(),
        };
        portfolio.remove(&code);
        self.save_portfolio(&portfolio).await
    }

    /// Mevcut fiyatlar üzerinden portföyün toplam değerini hesaplar.
    pub async fn portfolio_value(&self, current_prices: &HashMap<String, f64>) -> f64 {
        let portfolio = match self.load_portfolio().await {
            Some(p) => p,
            None => return 0.0,
        };
        let mut total: f64 = 0.0;
        for (code, entry) in &portfolio {
            if let Some(&price) = current_prices.get(code) {
                if let Some(quantity) = entry["quantity"].as_f64() {
                    total += price * quantity;
                }
            }
        }
        total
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
