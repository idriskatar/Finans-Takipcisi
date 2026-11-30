<#
.SYNOPSIS
Android yayın anahtarını (release keystore) üretir ve GitHub Secret değerlerini hazırlar.
.DESCRIPTION
Android Studio gerekmez; yalnızca keytool (JDK 17) gerekir. JDK yoksa winget ile kurulur.
Çıktılar betiğin bulunduğu klasöre yazılır; betiği depo dışında bir klasöre kopyalayıp çalıştırın.
.PARAMETER Force
Var olan bir keystore'u üzerine yazmak için kullanın (İMZA DEĞİŞİR; kullanıcılar bir kez kaldırıp kurmalı).
.PARAMETER Alias
Anahtar takma adı. Varsayılan: finans
.PARAMETER NoSecretsFile
release-secrets.txt dosyasını yazma (değerler yalnızca ekranda/panoda kalır).
.EXAMPLE
.\keystore.ps1
#>
[CmdletBinding()]
param(
  [switch]$Force,
  [string]$Alias = 'finans',
  [switch]$NoSecretsFile
)

$ErrorActionPreference = 'Stop'
$storePath = Join-Path $PSScriptRoot 'finans-release.jks'
$secretsPath = Join-Path $PSScriptRoot 'release-secrets.txt'
$dname = 'CN=Finans Takipcisi,O=Idris Katar,C=TR'

function New-RandomPassword {
  $bytes = New-Object byte[] 24
  $rng = [System.Security.Cryptography.RandomNumberGenerator]::Create()
  try { $rng.GetBytes($bytes) } finally { $rng.Dispose() }
  return ([BitConverter]::ToString($bytes).Replace('-', ''))
}

function Find-Keytool {
  if ($env:JAVA_HOME) {
    $p = Join-Path $env:JAVA_HOME 'bin\keytool.exe'
    if (Test-Path $p) { return $p }
  }
  $cmd = Get-Command keytool.exe -ErrorAction SilentlyContinue
  if (-not $cmd) { $cmd = Get-Command keytool -ErrorAction SilentlyContinue }
  if ($cmd) { return $cmd.Source }

  $roots = @(
    'C:\Program Files\Eclipse Adoptium',
    'C:\Program Files\Microsoft',
    'C:\Program Files\Java',
    (Join-Path $env:LOCALAPPDATA 'Programs\Eclipse Adoptium'),
    'C:\Program Files\Android\Android Studio\jbr'
  )
  foreach ($root in $roots) {
    if (Test-Path $root) {
      $hit = Get-ChildItem -Path $root -Filter keytool.exe -File -Recurse -ErrorAction SilentlyContinue |
        Select-Object -First 1
      if ($hit) { return $hit.FullName }
    }
  }
  return $null
}

Write-Host '== Android yayin anahtari uretimi ==' -ForegroundColor Cyan

if (Test-Path $storePath) {
  if (-not $Force) {
    throw "Var olan anahtar korundu: $storePath`nYeni anahtar uretmek imzayi degistirir. Ayni anahtari kullanin veya -Force ile bilincli olarak degistirin."
  }
  Write-Host 'UYARI: -Force ile mevcut anahtar ustune yaziliyor. Tum kullanicilar bir kez kaldurip kurmali.' -ForegroundColor Red
}

$keytool = Find-Keytool
if (-not $keytool) {
  $winget = Get-Command winget -ErrorAction SilentlyContinue
  if (-not $winget) {
    throw 'keytool bulunamadi ve winget yok. JDK 17 kurup JAVA_HOME ayarlayin (Eclipse Temurin / Microsoft OpenJDK).'
  }
  Write-Host 'keytool bulunamadi; winget ile Eclipse Temurin JDK 17 kuruluyor...' -ForegroundColor Yellow
  & winget install --id EclipseAdoptium.Temurin.17.JDK --accept-source-agreements --accept-package-agreements
  if ($LASTEXITCODE -ne 0) { throw "winget kurulumu basarisiz (cikis kodu $LASTEXITCODE)." }
  $keytool = Find-Keytool
}
if (-not $keytool) { throw 'Kurulum sonrasi keytool hala bulunamadi. JAVA_HOME ile JDK 17 yolunu verin.' }
Write-Host "keytool: $keytool"

# Store ve key aynı parola: apksigner çağrısında iki ayrı secret'a gerek kalmaz.
$storePass = New-RandomPassword
$keyPass = $storePass

Write-Host 'Anahtar uretiliyor...'
& $keytool -genkeypair -v -keystore $storePath -alias $Alias `
  -keyalg RSA -keysize 2048 -validity 10000 `
  -storepass $storePass -keypass $keyPass -dname $dname | Out-Null
if ($LASTEXITCODE -ne 0) { throw "keytool -genkeypair basarisiz (cikis kodu $LASTEXITCODE)." }

$check = & $keytool -list -v -keystore $storePath -storepass $storePass -alias $Alias | Out-String
if ($LASTEXITCODE -ne 0 -or -not ($check -match [regex]::Escape($Alias))) {
  throw 'Anahtar dogrulanamadi; cikti: ' + ($check -join "`n")
}

$base64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes($storePath))
try { Set-Clipboard -Value $base64; $clipboard = 'panoya kopyalandi' }
catch { $clipboard = 'pano erisilemedi; asagidaki degeri elle kopyalayin' }

$summary = @"
== GitHub Actions Secret degerleri ==

ANDROID_KEYSTORE_BASE64  -> $base64
ANDROID_KEYSTORE_PASSWORD -> $storePass
ANDROID_KEY_ALIAS        -> $Alias
ANDROID_KEY_PASSWORD     -> $keyPass

Base64 $clipboard.

Keystore: $storePath
"@
Write-Host $summary -ForegroundColor Green

if (-not $NoSecretsFile) {
  @"
ANDROID_KEYSTORE_BASE64=$base64
ANDROID_KEYSTORE_PASSWORD=$storePass
ANDROID_KEY_ALIAS=$Alias
ANDROID_KEY_PASSWORD=$keyPass
"@ | Set-Content -Path $secretsPath -Encoding UTF8
  Write-Host "Secret degerleri: $secretsPath" -ForegroundColor Yellow
  Write-Host "Bu dosya PAROLA icerir; GitHub'a yapistirdiktan sonra silin." -ForegroundColor Red
}

Write-Host @'
Siradaki adimlar:
  1) GitHub -> Settings -> Secrets and variables -> Actions -> New repository secret
     Yukaridaki 4 degeri tanimlayin.
  2) Release tag'ini gonderin (ornek: git tag v1.7.0; git push origin v1.7.0).
  3) Build Mobile logunda "Imza modu: release" gorunmeli.
  4) Debug imzali eski uygulamayi bir kez kaldirip yeni APK'yi kurun; sonraki surumler ustune guncellenir.
  5) keystore ve parolalari cevrimdisi yedekleyin; kaybolursa guncelleme yapilamaz.
'@ -ForegroundColor Cyan
