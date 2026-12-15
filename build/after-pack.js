const { spawnSync } = require('child_process');
const fs = require('fs');
const path = require('path');

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

function findRcedit() {
  const base = process.env.LOCALAPPDATA
    ? path.join(process.env.LOCALAPPDATA, 'electron-builder', 'Cache', 'winCodeSign')
    : null;
  if (base && fs.existsSync(base)) {
    for (const dir of fs.readdirSync(base)) {
      const candidate = path.join(base, dir, 'rcedit-x64.exe');
      if (fs.existsSync(candidate)) return candidate;
    }
  }
  return 'rcedit-x64.exe';
}

/**
 * afterPack hook: builder's own rcedit runs immediately after copying the
 * 188 MB electron executable and Windows Defender real-time scanning can lock
 * it, so the built-in commit fails. Re-run rcedit here with spaced retries,
 * after packaging assembly, before NSIS / portable targets compress the app.
 */
exports.default = async function afterPack(context) {
  if (context.electronPlatformName !== 'win32') return;

  const projectDir = context.packager.projectDir || process.cwd();
  const pkg = JSON.parse(
    fs.readFileSync(path.join(projectDir, 'package.json'), 'utf8'),
  );
  const productName = pkg.build.productName || context.packager.appInfo.productFilename;
  const exe = path.join(context.appOutDir, `${productName}.exe`);
  const icon = path.join(projectDir, 'build', 'icon.ico');

  if (!fs.existsSync(exe)) {
    console.warn('[afterPack] target exe not found, skip rcedit');
    return;
  }

  const rc = findRcedit();
  const args = [
    exe,
    '--set-version-string', 'FileDescription', pkg.description,
    '--set-version-string', 'ProductName', productName,
    '--set-version-string', 'LegalCopyright', pkg.build.copyright,
    '--set-file-version', pkg.version,
    '--set-product-version', `${pkg.version}.0`,
    '--set-version-string', 'InternalName', productName,
    '--set-version-string', 'OriginalFilename', '',
    '--set-version-string', 'CompanyName', 'cypowerAI',
  ];
  if (fs.existsSync(icon)) args.push('--set-icon', icon);

  for (let attempt = 1; attempt <= 8; attempt++) {
    const result = spawnSync(rc, args, { encoding: 'utf8' });
    if (result.status === 0) {
      console.log(`[afterPack] rcedit applied on attempt ${attempt}`);
      return;
    }
    const reason = result.stderr || (result.error && result.error.message) || `exit ${result.status}`;
    console.warn(`[afterPack] rcedit attempt ${attempt} failed: ${reason}`);
    await sleep(5000);
  }
  console.warn('[afterPack] rcedit failed after all retries; packaging continues without exe resource patch');
};
