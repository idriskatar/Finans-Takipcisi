//! Kaynakların kısa geçmişini diskte tutar (günlük JSONL dosyaları).
//! Amaç: grafik/sparkline ve portföy hesapları için hafif bir zaman serisi deposu.
use crate::storage::Storage;
use serde_json::{json, Value};
use std::path::PathBuf;
use tokio::fs;
use tokio::io::AsyncWriteExt;

/// Geçmiş örnekleme aralığı ve varsayılan saklama süresi.
pub const FLUSH_MINUTES: u64 = 5;
pub const DEFAULT_RETENTION_DAYS: u64 = 7;

fn date_part(at: &str) -> String {
    at.chars().take(10).collect()
}

fn bucket(at: &str) -> String {
    at.chars().take(16).collect()
}

pub struct HistoryStore {
    dir: PathBuf,
}

impl HistoryStore {
    pub fn from_storage(storage: &Storage) -> Self {
        let base = storage.path.parent().unwrap_or_else(|| std::path::Path::new("."));
        Self { dir: base.join("history") }
    }

    fn path(&self, source: &str, date: &str) -> PathBuf {
        self.dir.join(source).join(format!("{date}.jsonl"))
    }

    /// Bir örneği günlük dosyaya ekler. Aynı 5 dakikalık dilimde tekrar yazmaz.
    pub async fn append(&self, source: &str, at: &str, payload: Value) -> std::io::Result<()> {
        if bucket(at).is_empty() { return Ok(()); }
        fs::create_dir_all(self.dir.join(source)).await?;
        let path = self.path(source, &date_part(at));
        if let Ok(text) = fs::read_to_string(&path).await {
            if let Some(last) = text.lines().last().and_then(|l| serde_json::from_str::<Value>(l).ok()) {
                if bucket(last["at"].as_str().unwrap_or("")) == bucket(at) { return Ok(()); }
            }
        }
        let mut record = payload;
        if !record.is_object() { record = json!({}); }
        record["at"] = json!(at);
        let line = format!("{}\n", serde_json::to_string(&record).unwrap_or_default());
        let mut file = fs::OpenOptions::new().create(true).append(true).open(&path).await?;
        file.write_all(line.as_bytes()).await
    }

    /// `range` için kayıtları okur: `24h`, `7d`, `30d` veya `all`.
    pub async fn read(&self, source: &str, range: &str) -> Value {
        let empty = || json!({ "source": source, "range": range, "count": 0, "items": [] });
        let days = match range {
            "24h" => 1, "7d" => 7, "30d" => 30, "all" => 36500, _ => 7,
        };
        let cutoff_date = (chrono::Utc::now() - chrono::Duration::days(days))
            .format("%Y-%m-%d").to_string();
        let cutoff = chrono::Utc::now() - chrono::Duration::days(days);
        let mut entries = match fs::read_dir(self.dir.join(source)).await {
            Ok(e) => e,
            Err(_) => return empty(),
        };
        let mut items = Vec::new();
        while let Ok(Some(entry)) = entries.next_entry().await {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.ends_with(".jsonl") { continue; }
            if name.get(0..10).unwrap_or("").to_string() < cutoff_date { continue; }
            let text = match fs::read_to_string(entry.path()).await { Ok(t) => t, Err(_) => continue };
            for line in text.lines() {
                let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
                let Some(at) = v["at"].as_str() else { continue };
                let Ok(dt) = chrono::DateTime::parse_from_rfc3339(at) else { continue };
                if dt.with_timezone(&chrono::Utc) >= cutoff { items.push(v); }
            }
        }
        items.sort_by(|a, b| a["at"].as_str().unwrap_or("").cmp(b["at"].as_str().unwrap_or("")));
        json!({ "source": source, "range": range, "count": items.len(), "items": items })
    }

    /// Saklama süresinden eski günlük dosyaları siler.
    pub async fn prune(&self, days: u64) {
        let cutoff = (chrono::Utc::now() - chrono::Duration::days(days as i64))
            .format("%Y-%m-%d").to_string();
        let Ok(mut sources) = fs::read_dir(&self.dir).await else { return };
        while let Ok(Some(src)) = sources.next_entry().await {
            let Ok(mut files) = fs::read_dir(src.path()).await else { continue };
            while let Ok(Some(file)) = files.next_entry().await {
                let name = file.file_name().to_string_lossy().to_string();
                if name.ends_with(".jsonl") && name.get(0..10).unwrap_or("").to_string() < cutoff {
                    let _ = fs::remove_file(file.path()).await;
                }
            }
        }
    }
}

/// Anlık görüntüden zaman serisine yazılacak hafif kaydı çıkarır.
pub fn compact(source: &str, snap: &Value) -> Option<Value> {
    match source {
        "harem" => {
            let items = snap.as_array()?;
            Some(json!({
                "items": items.iter().map(|x| json!({
                    "code": x["code"], "buy": x["buy"], "sell": x["sell"]
                })).collect::<Vec<_>>()
            }))
        }
        "bist" => {
            let items = snap["items"].as_array()?;
            Some(json!({
                "index": snap["indexQuote"]["price"],
                "indexPct": snap["indexQuote"]["changePct"],
                "items": items.iter().map(|x| json!({
                    "code": x["code"], "price": x["price"], "pct": x["changePct"]
                })).collect::<Vec<_>>()
            }))
        }
        "tcmb" => {
            let mut map = serde_json::Map::new();
            for code in ["USD", "EUR", "GBP", "CHF"] {
                if let Some(item) = snap["today"]["items"][code].as_object() {
                    map.insert(code.to_string(), json!({ "buy": item["buy"], "sell": item["sell"] }));
                }
            }
            for code in ["USD", "XAU", "XAS"] {
                if let Some(item) = snap["hourly"]["items"][code].as_object() {
                    map.insert(format!("{code}H"), json!({ "buy": item["buy"] }));
                }
            }
            if map.is_empty() { None } else { Some(json!({ "items": Value::Object(map) })) }
        }
        "kripto" => {
            let items = snap["items"].as_array()?;
            Some(json!({
                "items": items.iter().map(|x| json!({
                    "code": x["code"], "usd": x["usd"], "tl": x["tl"], "pct": x["usdPct"]
                })).collect::<Vec<_>>()
            }))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> Storage {
        let dir = std::env::temp_dir().join(format!(
            "finans-history-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis()
        ));
        let _ = std::fs::create_dir_all(&dir);
        Storage::new(dir)
    }

    #[tokio::test]
    async fn append_read_and_dedupe() {
        let storage = tmp("basic");
        let store = HistoryStore::from_storage(&storage);
        let now = chrono::Utc::now();
        let at1 = (now - chrono::Duration::hours(2)).to_rfc3339();
        let at2 = (now - chrono::Duration::minutes(30)).to_rfc3339();
        store.append("bist", &at1, json!({"items": [{"code":"THYAO","price":280}]})).await.unwrap();
        store.append("bist", &at1, json!({"items": [{"code":"THYAO","price":281}]})).await.unwrap();
        store.append("bist", &at2, json!({"items": [{"code":"THYAO","price":282}]})).await.unwrap();
        let data = store.read("bist", "24h").await;
        assert_eq!(data["count"], 2);
        assert_eq!(data["items"][0]["items"][0]["price"], 280);
        let _ = std::fs::remove_dir_all(&storage.path.parent().unwrap());
    }

    #[tokio::test]
    async fn read_filters_old_records() {
        let storage = tmp("range");
        let store = HistoryStore::from_storage(&storage);
        let old = (chrono::Utc::now() - chrono::Duration::days(9)).to_rfc3339();
        let recent = chrono::Utc::now().to_rfc3339();
        store.append("kripto", &old, json!({"items": []})).await.unwrap();
        store.append("kripto", &recent, json!({"items": []})).await.unwrap();
        assert_eq!(store.read("kripto", "7d").await["count"], 1);
        assert_eq!(store.read("kripto", "30d").await["count"], 2);
        store.prune(7).await;
        assert_eq!(store.read("kripto", "30d").await["count"], 1);
        let _ = std::fs::remove_dir_all(&storage.path.parent().unwrap());
    }

    #[test]
    fn compacts_each_source() {
        let bist = json!({"indexQuote": {"price": 11000, "changePct": 1.2}, "items": [{"code":"THYAO","price":280,"changePct":2}]});
        let c = compact("bist", &bist).unwrap();
        assert_eq!(c["index"], 11000);
        assert_eq!(c["items"][0]["code"], "THYAO");

        let tcmb = json!({"today": {"items": {"USD": {"buy": 41.2, "sell": 41.3}}}, "hourly": {"items": {"XAU": {"buy": 5100}}}});
        let c = compact("tcmb", &tcmb).unwrap();
        assert_eq!(c["items"]["USD"]["buy"], 41.2);
        assert_eq!(c["items"]["XAUH"]["buy"], 5100);

        let kripto = json!({"items": [{"code":"BTC","usd":100000,"tl":4000000,"usdPct":2.5}]});
        assert_eq!(compact("kripto", &kripto).unwrap()["items"][0]["code"], "BTC");
        assert!(compact("harem", &json!([{"code":"ALTIN","buy":100,"sell":110}])).is_some());
        assert!(compact("unknown", &json!({})).is_none());
    }
}
