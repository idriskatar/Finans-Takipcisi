# Otomatik güncelleme kurulumu

Repo: **https://github.com/idriskatar/Finans-Takipcisi**

Masaüstü uygulaması GitHub Releases üzerinden **imzalı** güncelleme alır.
Mobil uygulama GitHub Releases'ı kontrol eder ve yeni APK'yı tarayıcıda açar
(Play Store kullanılmaz; kurulum onayı kullanıcıda kalır).

## 1. GitHub Secrets (zorunlu)

Repo → **Settings → Secrets and variables → Actions → New repository secret**:

| Secret | Değer |
|---|---|
| `TAURI_SIGNING_PRIVATE_KEY` | Özel anahtarın base64 metni (uzunluğu **348 karakter** olmalı) |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | Anahtar üretirken verilen parola |

> Özel anahtar **asla** depoya eklenmez (`.gitignore` → `*.key`). Zip içinde de yoktur.
> Workflow secret değerindeki boşluk/tırnak/satır sonunu temizleyip dosyaya yazar;
> logda `anahtar uzunluğu: 348` görmelisiniz. Farklı bir sayı görürseniz değer yanlış
> kopyalanmış demektir.

### Anahtar üretimi (v1.8.0)

```bash
npm exec --yes -- @tauri-apps/cli@2 signer generate -w <depo-dışı-güvenli-klasör>/tauri.key
```

Komut parola sorar; **public key**'i ekrana basar, özel anahtarı `-w` ile verilen
dosyaya yazar. Yapılacaklar:

1. Public key'i `desktop/src-tauri/tauri.conf.json` → `plugins.updater.pubkey` alanına kopyala.
2. Özel anahtar dosyasının içeriğini `TAURI_SIGNING_PRIVATE_KEY` secret'ına, parolayı
   `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` secret'ına yapıştır.
3. Anahtarı ve parolayı çevrimdışı yedekle; ikisi birden kaybolursa güncelleme imzalanamaz.

**Tek seferlik geçiş:** public key değiştiği için v1.8.0 öncesi masaüstü kurulumları
yeni imzayı doğrulayamaz. Kullanıcılar v1.8.0'ı bir kez manuel kurmalı; sonraki
sürümler otomatik güncellenir. Android imza anahtarı bundan etkilenmez.

## 2. Masaüstü akışı

- `cargo tauri build` sırasında Tauri, paketleri özel anahtarla imzalar ve
  `*.sig` dosyalarını üretir (`bundle.createUpdaterArtifacts: true`).
- `Build Desktop` workflow'u paketleri Actions Artifacts'a yükler.
- `release` job'u `scripts/generate-latest.mjs` ile **`latest.json`** üretir ve
  taslak Release'e ekler.
- Uygulama açılışta şu adresi kontrol eder:
  ```
  https://github.com/idriskatar/Finans-Takipcisi/releases/latest/download/latest.json
  ```
- Yeni sürüm varsa Tauri'nin yerel güncelleme penceresi çıkar; onayla birlikte
  indirir ve kurar.

İlk sürümde secret'lar tanımlı değilse `.sig` dosyaları oluşmaz, `latest.json`
boş platform listesiyle yayınlanır ve güncelleme çalışmaz. Secret'ları ekleyip
yeniden çalıştırmak yeterlidir.

## 3. Mobil akışı

- Uygulama açılışta ve 6 saatte bir GitHub API'sini çağırır
  (`check_update` invoke komutu).
- Yeni sürüm varsa üstte **"Yeni sürüm X hazır — İndir"** şeridi görünür.
- **İndir** düğmesi `open_url` komutuyla APK bağlantısını sistem tarayıcısında açar;
  kullanıcı indirip kurar.
- `tauri-plugin-opener` + `opener:default` izni kullanılır. Play Store gerekmez.

Bu yöntem "sessiz kurulum" değildir. Android'de sessiz kurulum için
`REQUEST_INSTALL_PACKAGES` izni + FileProvider + native Intent köprüsü gerekir;
bu ayrı bir iş olarak eklenebilir.

### Android yayın anahtarı (önerilir)

`Build Mobile` workflow'u, aşağıdaki secret'lar **tanımlıysa** APK'yı kalıcı yayın
anahtarıyla imzalar; tanımlı değilse eskisi gibi geçici debug anahtarı kullanılır.

| Secret | Değer |
|---|---|
| `ANDROID_KEYSTORE_BASE64` | Keystore dosyasının base64 çıktısı (`base64 -w0 release.jks`) |
| `ANDROID_KEYSTORE_PASSWORD` | Keystore parolası |
| `ANDROID_KEY_ALIAS` | Anahtar takma adı (ör. `finans`) |
| `ANDROID_KEY_PASSWORD` | Anahtar parolası (opsiyonel — yanlış girilirse workflow store parolasını dener) |

> **Not:** PKCS12 keystore'larda key parolası store parolasıyla aynıdır. Workflow
> iki secret'ı da sırayla sınayıp çalışanı kullanır; değerleri log'a yazmaz. Bu
> yüzden `ANDROID_KEY_PASSWORD` yanlış tanımlanmış olsa bile build devam eder.

Anahtarı yerelde üretmek için (Java `keytool` gerekir):

```bash
keytool -genkeypair -v -keystore release.jks -alias finans \
  -keyalg RSA -keysize 2048 -validity 10000
base64 -w0 release.jks      # Windows PowerShell: [Convert]::ToBase64String([IO.File]::ReadAllBytes('release.jks'))
```

Keystore'u **asla** depoya eklemeyin; password/alias dahil dört değeri GitHub Secret
olarak saklayın ve çevrimdışı bir yedeğini alın. Anahtar kaybolursa yüklü
uygulamaları güncellemek imkânsız olur. `versionCode` sürümden türetilir
(`1.8.0 → 1007004`); tag'de sürümü yükseltmek yeterlidir.

**Tek adımda üretim:** `scripts/keystore.ps1` dosyasını depo dışında bir klasöre
kopyalayıp PowerShell'de çalıştırın. Android Studio gerekmez; JDK yoksa betik
`winget` ile Temurin 17'yi kurar, anahtarı üretir, base64'ü panoya kopyalar ve dört
secret değerini `release-secrets.txt` içine yazar (dosya parola içerir, işiniz bitince
silin). Var olan bir anahtarın üzerine yazmak için `-Force` gerekir — bu imzayı
değiştirir ve kullanıcıların bir kez kaldırıp kurmasına yol açar.

**Tek seferlik geçiş:** debug anahtarıyla imzalanmış bir APK'nın üzerine yayın
anahtarlı sürüm **kurulamaz** (`INSTANCE_ID` / imza uyuşmazlığı). Kullanıcılar
mevcut uygulamayı kaldırıp yenisini kurmalıdır; bu, uygulama verilerini de siler.
Bu yüzden Ayarlar → **Veri yedeği** bölümünden JSON yedeği alınmasını önerin.
Anahtar değişikliğinden sonra tüm güncellemeler kaldırmadan çalışır.

**Bilinmeyen kaynaklardan kurulum:** APK, GitHub Releases üzerinden dağıtılır.
Kullanıcı indirdikten sonra Android "Bilinmeyen uygulamaları yükle" iznini
tarayıcıya/dosya yöneticisine verir ve "Güncelle"yi seçer. Play Store şart değildir;
Play Protect uyarısı çıkarsa "Yine de yükle" seçeneği kullanılabilir. İleride Play
Store'a çıkılırsa Play App Signing farklı bir anahtar kullanabilir; bu durumda
sideload ve Play sürümleri birbirinin üzerine güncellenemez.

## 4. Sürüm yayınlama

```bash
git tag v1.8.0
git push origin v1.8.0
```

- **Build Desktop** → taslak Release (exe/dmg/AppImage + `latest.json`)
- **Build Mobile** → `android-install-apk` artifact'i (imzalı APK)

Sürüm **yayınlanır** (`draft: false`); aksi halde `releases/latest/download/...`
linkleri çalışmaz. Paket adları sürümden bağımsızdır:
`Finans-Takipcisi-Windows-setup.exe`, `Finans-Takipcisi-Android.apk` — böylece
README'deki `latest/download` linkleri her sürümde geçerli kalır.
