// Sürümün tüm platformlarda ve dokümanlarda aynı olduğunu doğrular.
// Çalıştırma: node scripts/check-version.mjs [v1.8.0]
// Tag argümanı verilmezse GITHUB_REF_NAME (CI) kullanılır.
import fs from 'node:fs';
import path from 'node:path';

const root = path.resolve(import.meta.dirname, '..');
const rawTag = (process.argv[2] ?? process.env.GITHUB_REF_NAME ?? '').trim();
// PR/branch çalıştırmalarında GITHUB_REF_NAME dal adıdır; yalnızca vX.Y.Z etiketlerini denetle.
const tag = /^v\d+\.\d+\.\d+/.test(rawTag) ? rawTag : '';

const checks = [
  ['package.json', /"version":\s*"([^"]+)"/],
  ['core/Cargo.toml', /^version\s*=\s*"([^"]+)"/m],
  ['desktop/src-tauri/Cargo.toml', /^version\s*=\s*"([^"]+)"/m],
  ['mobile/src-tauri/Cargo.toml', /^version\s*=\s*"([^"]+)"/m],
  ['desktop/src-tauri/tauri.conf.json', /"version":\s*"([^"]+)"/],
  ['mobile/src-tauri/tauri.conf.json', /"version":\s*"([^"]+)"/],
  ['desktop/frontend/index.html', /Sürüm\s+(\d+\.\d+\.\d+)/],
  ['mobile/frontend/index.html', />v(\d+\.\d+\.\d+)<\/span>/],
  ['README.md', /Güncel sürüm:\s*v?(\d+\.\d+\.\d+)/],
  ['CHANGELOG.md', /^##\s+(\d+\.\d+\.\d+)\s+\(/m],
];

const seen = new Map();
for (const [file, pattern] of checks) {
  const text = fs.readFileSync(path.join(root, file), 'utf8');
  const match = text.match(pattern);
  if (!match) {
    console.error(`HATA: ${file} içinde sürüm bulunamadı.`);
    process.exit(1);
  }
  seen.set(file, match[1]);
}

const versions = [...new Set(seen.values())];
if (versions.length !== 1) {
  console.error('HATA: sürümler tutarsız:');
  for (const [file, version] of seen) console.error(`  ${version}  ${file}`);
  process.exit(1);
}

const version = versions[0];
if (tag && tag.replace(/^v/, '') !== version) {
  console.error(`HATA: tag ${tag}, sürüm ${version} ile uyuşmuyor.`);
  process.exit(1);
}
console.log(`Sürüm tutarlı: ${version} (${seen.size} dosya)${tag ? ` · tag ${tag}` : ''}`);
