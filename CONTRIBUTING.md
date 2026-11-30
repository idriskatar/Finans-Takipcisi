# Katkı rehberi

Finans Takipçisi açık kaynaklıdır (MIT). Katkılar memnuniyetle karşılanır.

## Geliştirme ortamı

- Rust (stable, MSVC toolchain on Windows) — https://rustup.rs
- Tauri v2 prerequisite'leri — https://v2.tauri.app/start/prerequisites/
- Windows: WebView2 (Windows 11'de hazır), NSIS / WiX (paketleme için)

```bash
cd desktop/src-tauri
cargo tauri dev
```

Testler ve sürüm kontrolü (CI'da da aynı komutlar çalışır):

```bash
cargo test --manifest-path core/Cargo.toml
node --test scripts/*.test.mjs
node scripts/check-version.mjs
```

## Kod yapısı

| Dizin / dosya | Açıklama |
|---|---|
| `core/src/sources/harem.rs` | Socket.IO (Engine.IO) istemcisi + veri normalizasyonu |
| `core/src/sources/tcmb.rs` | TCMB XML ayrıştırma (gösterge + saat başı) |
| `core/src/sources/bist.rs` | BIST listesi + Yahoo Finance (çerez/crumb + chart yedeği) |
| `core/src/sources/kripto.rs` | Binance + BtcTurk REST/WebSocket, anlık görüntü |
| `core/src/server.rs` | axum REST + SSE uç noktaları |
| `core/src/state.rs` | Paylaşılan durum ve yayın (broadcast) kuyrukları |
| `desktop/frontend/index.html` | Masaüstü arayüzü, tema, ayarlar, favoriler, hakkında |
| `mobile/frontend/index.html` | Mobil arayüz (invoke API, alt navigasyon) |

## Kurallar

- Veri kaynaklarına saygılı olun: istek aralıklarını kısaltmayın.
- Arayüz metinleri Türkçe, DOM yazımları `textContent` ile yapılmalı.
- Yeni bağımlılık eklemeden önce `cargo test`, `cargo check` ve `cargo tauri build` başarısını doğrulayın.
- Sürüm değiştirirken README, CHANGELOG, Cargo/tauri config ve arayüzlerdeki sürümü birlikte güncelleyin (`check-version.mjs` denetler).
- Lisans bildirimi (© 2026 İdris KATAR) korunmalıdır.

## Sorun bildirme

GitHub Issues üzerinden; platform, sürüm ve yeniden üretme adımlarını ekleyin.
Yatırım tavsiyesi içermeyen, bilgilendirme amaçlı bir araçtır.
