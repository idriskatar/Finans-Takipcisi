# Değişiklik kaydı

## 1.9.1 (2026-12-24)

### Düzeltildi
- **TCMB TLS doğrulaması:** `www.tcmb.gov.tr` TLS el sıkışmasında ara sertifikasını göndermediği için `rustls` bağlantıları reddediliyordu; resmi `GeoTrust EV RSA CA G2` ara sertifikası güven deposuna eklendi ve geçici ağ hatalarında son geçerli verinin korunması sağlandı.
- **Mobil Harem Altın kartları:** `renderHarem()` içindeki düz nesne aktarımı nedeniyle her kartta görünen `[object Object]` metni giderildi; şüpheli spread uyarıları düzgün DOM elemanı olarak çiziliyor.
- **Mobil kart detayları:** Açılan `<details>` bölümleri artık 5 sn'lik veri yenilemelerinde kendiliğinden kapanmıyor (`openDetails` durumu korunuyor).
- **`portfolio_value` komutu:** Masaüstü ve mobilde `async fn` içindeki `block_on` çağrısı `.await` ile değiştirildi.
- **Harem Altın hata bildirimi:** Cloudflare Turnstile kaynaklı `HTTP 403` yanıtı Kaynak Durumu ekranında anlaşılır mesajla gösteriliyor.

### Değiştirildi
- Masaüstü `Cargo.toml` içindeki kullanılmayan doğrudan bağımlılıklar ve boş `desktop/src-tauri/src/sources` klasörü temizlendi.
- Dokümanlardaki iş akışı ve sprint kayıtları güncellendi.
- Tüm platformlarda sürüm **1.9.1**.

## 1.9.0 (2026-12-02)

### Eklendi
- Portföy yönetimi: kod / alış fiyatı / adet / tarih ile pozisyon ekleme-güncelleme ve silme; masaüstü ile mobilde gerçek portföy sekmesi.
- Güncel fiyatla değer, maliyet, kâr/zarar ve pozisyon bazlı kırılım (`portfolio_summary`); masaüstünde `/portfolio` GET/POST/DELETE uç noktaları, mobilde `portfolio_summary` invoke komutu.
- Portföy değer grafiği: 7 günlük geçmiş örneklerinden 5 dakikalık noktalarla çizilen canvas grafiği. Chart.js CDN bağımlılığı kaldırıldı; çevrimdışı da çalışır.
- `AppState::current_prices()`: HAREM satış, TCMB alış, BIST son ve kripto TL fiyatlarını koda göre birleştiren ortak değerleme kaynağı.
- 4 yeni test: güncel fiyatla değerleme, fiyat yoksa alış fiyatına düşme, kaynak fiyatlarının birleşimi ve `/portfolio` uç noktaları.

### Düzeltildi
- `portfolio_value` alış fiyatını kullanıyor, güncel fiyatı yok sayıyordu. Artık güncel fiyatla hesaplar; fiyat bulunamazsa alış fiyatına düşer ve arayüzde `≈` ile işaretlenir.
- Masaüstündeki Portföy sekmesi yer tutucuydu (değer `localStorage`'dan geliyor, grafik boştu); artık uygulama veri dosyasındaki gerçek pozisyonlara bağlı.
- `core/src/storage.rs` içindeki kullanılmayan `AppState` import uyarısı giderildi.

### Değiştirildi
- Tüm platformlarda sürüm **1.9.0**; Android sürüm kodu sürümden otomatik türetilir.

## 1.8.0 (2026-11-30)

### Eklendi
- `core/src/history.rs`: 5 dakikalık zaman serisi deposu (günlük JSONL, 7 gün saklama),
  `GET /history` uç noktası ve mobil `history` invoke komutu. Grafik/portföy altyapısı.
- `core/tests/api.rs`: axum uç noktaları için entegrasyon testleri (`tower::oneshot`).
- `core/` için 24 birim testi: Harem normalizasyonu, TCMB XML (Türkçe ondalık, sayısal
  varlıklar), BIST CSV/Yahoo (yedek chart, crumb doğrulaması), kripto (Binance/BtcTurk
  yedekleri, TL tahmini), disk önbelleği ve geçmiş deposu.
- `scripts/generate-latest.mjs` için `node --test` testleri ve tüm platformlarda sürüm
  tutarlılığını denetleyen `scripts/check-version.mjs`.
- CI: `ci.yml` iş akışı her push/PR'da `cargo test`, `node --test` ve sürüm kontrolünü çalıştırıyor.
- Mobil: favori/ayar yedeği için JSON dışa aktarma / içe aktarma (Ayarlar → Veri yedeği).
- Mobil: fiyat alarmı tetiklendiğinde uygulama içi bildirime ek olarak işletim sistemi bildirimi.
- Kripto anlık görüntüsünde `meta.estimatedCount` (TL'si tahmini coin sayısı); kaynak durumunda gösterilir.
- Android dağıtımında isteğe bağlı **yayın anahtarı** desteği (GitHub Secret'ları tanımlanınca
  debug imzası yerine yayın imzası kullanılır). Ayrıntılar: `UPDATE_SETUP.md`.

### Düzeltildi
- Masaüstü güncelleme: `Build Desktop` artifact listesine `*.sig` dosyaları eklendi;
  yeni Tauri imzalama anahtarı üretildi ve `tauri.conf.json` public key'i güncellendi.
  Secret'lar tanımlandığında `latest.json` artık dolu platform listesiyle yayınlanır.
  v1.8.0 öncesi masaüstü kurulumları için tek seferlik manuel güncelleme gerekir.

### Değiştirildi
- Tüm platformlarda sürüm **1.8.0**; Android `versionCode` otomatik olarak 1008000 olur.
- "Bayat" eşiği (`freshMs`, 5 dk) kaynaklarda tek noktadan tanımlanır ve anlık görüntülere eklenir.
- Kaynak durumu panellerinde bayatlık, yedek liste/chart ve tahmini TL sayısı gösterilir.
- Yahoo crumb'u HTML hata sayfası döndürürse doğrudan `v8/chart` yedeğine geçilir.
- Dokümanlar güncellendi: `BUILD_REPORT.md` güncel sürüm, `MOBILE_PLAN.md` madde numaraları,
  README/Test ve dağıtım notları.

## 1.6.4 (2026-11-27)

### Eklendi
- Masaüstü: açılışta imzalı GitHub `latest.json` üzerinden sürüm kontrolü ve yeni sürüm bulunduğunda uygulama içi güncelleme popup'ı.
- Masaüstü Ayarlar bölümüne güncelleme durumu ve "İndir ve yükle" düğmesi; yeni sürüm yoksa indirme seçeneği görünmüyor.

### Değiştirildi
- Sürüm kontrolü açılışta, Ayarlar açıldığında ve 6 saatte bir yapılıyor; indirme/updater Rust tarafındaki Tauri updater komutlarıyla gerçekleşiyor.

## 1.6.3 (2026-11-27)

### Düzeltildi
- Mobil: yeni sürüm yokken de üstte görünen "İndir" şeridi kaldırıldı. `hidden` niteliği artık `display` atayan sınıflar tarafından geçersiz kılınmıyor; sürüm güncel olduğunda, kontrol başarısız olduğunda veya APK bağlantısı bulunmadığında şerit kapalı kalıyor.

## 1.6.2 (2026-11-27)

### Değiştirildi
- Ekrana sığan sabit üst bar ve kayan barlar artık ortalanıyor; sola dayalı kalma giderildi.
- Dikey kaydırma çubuğu varsayılan olarak gizli; imleç sağ kenara geldiğinde veya sayfa kaydırıldığında belirip kısa süre sonra yeniden kayboluyor. Çubuk görünürken sayfa genişliği değişmiyor.

### Düzeltildi
- Üst barda sığma ölçümü yalnızca kayar alanı değil, sabit endeks kartı dahil tüm satırı baz alıyor.

## 1.6.1 (2026-11-27)

### Değiştirildi
- Sabit bar: BIST 100 endeksi her zaman sabit kalır; döviz ve altın kartları yalnızca ekrana sığmadığında kayar hale gelir.
- Diğer kayan barlar (yükselen/düşen hisseler, sarrafiye, kripto): içerik ekrana sığıyorsa sabit, sığmıyorsa kayar; karar pencere boyutu değiştiğinde yeniden hesaplanır ve kaydırma hızı içerik genişliğine göre ayarlanır.

## 1.6.0 (2026-11-27)

### Eklendi
- GitHub Releases üzerinden otomatik güncelleme: masaüstünde imzalı Tauri updater
  (`latest.json`), mobilde sürüm kontrolü + APK indirme şeridi.

### Değiştirildi
- Sürüm tüm platformlarda **1.6.0** olarak hizalandı.

## 1.1.0 (2026-11-25)

### Eklendi
- **Kaynak durumu paneli** (Ayarlar): Harem/TCMB/BIST/Kripto için bağlantı durumu,
  son veri saati ve hata mesajı; disk önbelleğinden gelen veriler "son kayıt" olarak işaretli.
- **Disk önbelleği**: son başarılı veri `app_data_dir/cache/*.json` içine yazılır; açılışta
  ağdan önce yüklenir, çevrimdışıyken de ekran dolu kalır.
- **Favori aktarımı**: Favoriler sekmesinde Dışa aktar / İçe aktar düğmeleri (JSON).
- **Fiyat alarmı**: her favori için eşik fiyat ve yön (↑/↓); eşik aşılınca uygulama içi
  bildirim, 5 dk aynı alarm tekrarı engellenir.
- **Yeni uygulama simgesi**; pencere başlık çubuğuna da açıkça uygulandı (`image-png`).

## 1.0.0 (2026-11-23)

### Eklendi
- Rust + Tauri v2 çok platformlu masaüstü uygulaması (`desktop/`)
- Dört veri kaynağının Rust portu: Harem Socket.IO, TCMB XML, BIST 100/Yahoo, Binance + BtcTurk
- Gömülü axum HTTP sunucusu ve SSE akışları
- Favoriler sekmesi ve tüm tablolara yıldız (☆/★) düğmeleri, kalıcı seçim
- Açık / koyu / sistem tema desteği
- Ayarlar sekmesi (tema, yenileme aralıkları, spread eşiği)
- Hakkında sekmesi (İdris KATAR, veri kaynakları, MIT)
- Üç durumlu sütun sıralaması (azalan → artan → sıralamasız)
- MIT lisansı, GitHub Actions çok platformlu derleme iş akışı, katkı ve kurulum rehberleri
- Windows NSIS kurulum paketi derleme betiği

### Düzeltildi
- Uygulama adı **Finans Takipçisi** olarak değiştirildi; Harem yalnızca kaynak olarak kaldı
- Kullanıcının sağladığı coin görseli uygulama simgesi yapıldı
- Ayarlar ve favoriler artık uygulama veri klasöründeki `user-data.json` dosyasına
  kaydediliyor; rastgele port kaynaklı `localStorage` kaybı giderildi, sabit port kullanılıyor
- TCMB/BIST verisi gelmediğinde otomatik yeniden deneme eklendi: hata/boş yanıt "başarılı"
  sayılmıyor; arayüz 5 sn'de bir, sunucu 5 sn'de bir tekrar deniyor, sekme açılınca da
  hemen yenileniyor. "Yenile" tuşuna basma ihtiyacı kalktı.
