// latest.json üretiminin platform eşlemesini ve imza doğrulamasını test eder.
// Çalıştırma: node --test scripts/generate-latest.test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { spawnSync } from 'node:child_process';

const script = path.resolve(import.meta.dirname, 'generate-latest.mjs');

function run(files, { version = '1.7.0', tag = 'v1.7.0' } = {}) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'finans-latest-test-'));
  try {
    for (const [name, content] of Object.entries(files)) {
      const target = path.join(dir, name);
      fs.mkdirSync(path.dirname(target), { recursive: true });
      fs.writeFileSync(target, content);
    }
    const result = spawnSync(process.execPath, [script, dir, version, tag], {
      encoding: 'utf8',
      env: { ...process.env, GITHUB_REPOSITORY: 'test/repo' },
    });
    if (result.status !== 0) throw new Error(result.stderr || 'generate-latest başarısız');
    const output = result.stdout + result.stderr;
    return { latest: JSON.parse(fs.readFileSync(path.join(dir, 'latest.json'), 'utf8')), stdout: output };
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

test('imzalı paketleri platform anahtarlarına eşler', () => {
  const { latest, stdout } = run({
    'Finans Takipçisi_1.7.0_x64-setup.exe': 'exe',
    'Finans Takipçisi_1.7.0_x64-setup.exe.sig': '  imza-windows\n',
    'app_aarch64.dmg': 'dmg',
    'app_aarch64.dmg.sig': 'imza-mac',
    'app-x86_64.dmg': 'dmg',
    'app-x86_64.dmg.sig': 'imza-mac-intel',
    'Finans_Takipcisi.AppImage': 'appimage',
    'Finans_Takipcisi.AppImage.sig': 'imza-linux',
  });
  assert.deepEqual(Object.keys(latest.platforms).sort(), [
    'darwin-aarch64', 'darwin-x86_64', 'linux-x86_64', 'windows-x86_64',
  ]);
  assert.equal(latest.version, '1.7.0');
  assert.equal(latest.platforms['windows-x86_64'].signature, 'imza-windows');
  assert.equal(
    latest.platforms['windows-x86_64'].url,
    'https://github.com/test/repo/releases/download/v1.7.0/Finans%20Takip%C3%A7isi_1.7.0_x64-setup.exe',
  );
  assert.match(stdout, /windows-x86_64/);
});

test('imza yoksa boş platform listesi ve uyarı üretir', () => {
  const { latest, stdout } = run({ 'Finans-Takipcisi-Windows-setup.exe': 'exe' });
  assert.deepEqual(latest.platforms, {});
  assert.match(stdout, /imzalı paket bulunamadı/);
});

test('yedek Linux deb paketi güncellemeye eklenmez', () => {
  const { latest } = run({
    'Finans-Takipcisi-Linux.deb': 'deb',
    'Finans-Takipcisi-Linux.deb.sig': 'imza-deb',
  });
  assert.deepEqual(latest.platforms, {});
});
