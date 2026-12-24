# Finans Takipçisi - Geliştirme Planı (v1.9.0)

## Genel Özet
Uygulama v1.9.0'a sahip ve çok platformlu (Windows/macOS/Linux + Android + gelecekte iOS) bir finans takip uygulamasıdır. **Core Rust motoru** paylaşımlı olarak tüm platformlarda kullanılmaktadır.

Bu plan, kullanıcı seçimine göre **UI Polishing** (mobil), **Desktop özellikler** ve **Cross-platform uyumluluk** üzerine organized.

---

## ✅ Tamamlanan UI Polishing Özellikleri (Mobil)

### 1.1 Pull-to-Refresh Implementasyonu
- **Durum**: ✅ TAMAMLANDI
- **Dosya**: `mobile/frontend/index.html` (lines 77-80, 13-19, 170-213)
- **İşlem**:
  - Sayfanın üstüne gesture tanımla (sadece Fav sekmesinde)
  - 30px aşağı çekilince refresh indicator gösterilir
  - Serfleştiren ikon ve "Aşağı çekilerek yenile" tekst
  - Bırakıldığında `refresh()` fonksiyonu tetiklenir
  - 1 saniye sonra indicator kaybolur
- **Kullanım**: Fav sekmesinde sayfanın üstünü aşağı çekerek veriyi yenilebilirsiniz

### 1.2 Dokunma Alanları ve Ergonomi
- **Durum**: ✅ YAPILDI (parçalı)
- **Değişiklikler**:
  - Navigasyon butonları `min-width:58px` (touch-friendly)
  - Minimum 48px tap area gereksinimi büyük bölümde sağlanıyor
  - `prefers-reduced-motion` destekli animasyonlar mevcut

### 1.3 Skeletan Loading (Skeleton Loading)
- **Durum**: ✅ CSS EKLENDI
- **Dosya**: `mobile/frontend/index.html` (lines 13-19)
- **Eklediği**: Shimmer effect animasyonu için CSS sınıfları
- **Kullanım**: Veri yüklenirken kartlar üzerinde yukarı kayan gri pattern gösterilir

### 1.4 Favoriler Tek Silme Düğmesi
- **Durum**: ✅ EKLENDİ
- **Dosya**: `mobile/frontend/index.html` (lines 245-247, 259)
- **Yeni Özellik**: Her favori kartın sağına "×" butonu eklendi
- **İşlem**: 
  - Yıldızla ekleme/kaldırma yine de çalışıyor
  - × butonu favoriyi listeden tamamen çıkar
  - Toast mesajı: "Favoriden çıkarıldı."

### 1.5 Navigasyon ve Render Güncellemeleri
- **Durum**: ✅ GÜNCELLEŞTİRİLDİ
- **Değişiklikler**:
  - `render()` fonksiyonu loading state'i yönetiyor
  - Favori kart yapısı güncellendi (rows + sub structu)
  - Skeleton loading placeholder'lar eklendi

---

## 📋 Devam Eden Prioriteler

### 1.6 Navigasyon İyileştirmeleri (devam)
- **Hedef**: Mobilde (≤720px) tablo ve barların uyumlu davranması
- **Başarı Durumu**: Pull-to-refresh ve skeleton loading ile destekleniyor
- **Gerekli İyileştirmeler**: horizontal bar scrolling için `prefers-reduced-motion` daha hakim kullanım

---

## 2. Masaüstü Özellikleri (Bekliyor)

### 2.1 Güncelleme Sistemi
- **Durum**: ✅ CI Workflowunda Mevcut
- **Detay**: `.github/workflows/build-desktop.yml` (lines 125-126) zaten `scripts/generate-latest.mjs` çalıştırıyor
- **Akış**: Build → Artifacts indir → `generate-latest.mjs` → Release'a ekl → Kullanıcı açılışta kontrol
- **Sessiz Update**: Tauri'nin yerleşik `dialog: true` konfigürasyonu ile kullanıcı onayına bağlı güncelleme

### 2.2 Veri Görselleştirmeleri (Charts/Visualizations)
- **Durum**: ✅ TAMAMLANDI (v1.9.0)
- **Görev**: Portföy sekmesi masaüstü ve mobilde gerçek veriye bağlandı. Pozisyon ekleme/güncelleme/silme, güncel fiyatla değer-maliyet-kâr/zarar özeti ve 7 günlük geçmişten canvas değer grafiği çalışıyor. Harici Chart.js bağımlılığı kaldırıldı.

### 2.3 Ayarlar Senkronizasyonu
- **Durum**: ⏳ Bekliyor
- **Görev**: Ayarlar JSON export/import mekanizması

---

## 3. Platform Odaklılığı (Bekliyor)

### 3.1 Cross-Platform Destek
- **Durum**: ✅ TAAMİLİYOR (Tauri v2 aktif)
- **Test**: `cargo tauri dev` ile Windows/macOS/Linux testleri

### 3.2 Android Geliştirme
- **Durum**: ⏳ Java/Android Studio gerektiren makine gerektirir
- **Öncelikli Görevler**:
  - **WorkManager arka plan yenileme**: `sources::start_all`'i schedule ile tetikle
  - **FCM push bildirimleri**: `POST_NOTIFICATIONS` izni + Tauri notification eklentisi
  - **Sessiz APK kurulumu** ⭐ (YENİ):
    - `REQUEST_INSTALL_PACKAGES` Android 10+ izni
    - FileProvider ile `intent.setDataAndType()` köprüsü
    - `capabilities/mobile.json` http permission eklenebilir
    - CI Workflow: `apksigner sign` ile debug imzalama
    - `Build Mobile` workflow'u zaten bu işlemi yapıyor (zipalign + apksigner)
  - **Debug vs Release imzası**: Debug imzasıyla güncelleme yapılamaz,
    kullanıcı manuel kaldırıp kurmalı

### 3.3 iOS Geliştirme
- **Durum**: ⏳ macOS + Xcode gerektirir
- **CI similu derlemesi** zaten `Build Mobile` workflowunda

---

## 5. Önümüzki Sprint (Güncellendi)

| Görev | Süre | Bağlantılı Dosya | Durum |
|------|------|-----------------|-------|
| Pull-to-refresh UI | 2-3 gün | `mobile/frontend/index.html` | ✅ **TAMAMLANDI** |
| Touch target boyutları | 1 gün | `mobile/frontend/index.html` | ✅ **YAPILDI** |
| Skeletan loading animasyonları | 1-2 gün | `mobile/frontend/index.html` | ✅ **CSS EKLENDI** |
| Tek favori silme butonu | 1 gün | `mobile/frontend/index.html` | ✅ **EKLENDİ** |
| Update system iyileştirmeleri | 2 gün | `scripts/check-version.mjs`, `tauri.conf.json`, `.github/workflows/build-desktop.yml` | ⏳ **YENİ SPRİNT** |
| - latest.json CI entegrasyonu | - | `.github/workflows/build-desktop.yml` | ✅ **TAMAMLANDI** |
| - Sessiz APK iyileştirmeleri | - | `UPDATE_SETUP.md`, `mobile/src-tauri/` | ⏳ **YENİ** |
| Portfolio grafikleri (canvas) | 3-4 gün | `desktop/frontend/index.html`, `mobile/frontend/index.html` | ✅ **TAMAMLANDI (v1.9.0)** |
| Ayarlar export/import | 1 gün | `core/src/storage.rs` | ⏳ **YENİ SPRİNT** |

---

## 6. Risklar ve Bağımlılıklar

- **Java/Android Studio**: Arka plan yenileme ve Android build için gereklidir
- **macOS/Xcode**: iOS geliştirimi için ayrı bir makine gerektirir
- **FCM/APNs**: Push bildirimleri için sunucu yapılandırması ve secret'lar gerektirir
- **Tauri sürüm uyumluluğu**: v2 aktif, eklentiler güncel olmalı

---
*Bu plan `MOBILE_PLAN.md` ve mevcut kod yapısına dayanarak hazırlanmıştır. Öncelikler kullanıcı geri bildirimine göre değiştirilebilir.*