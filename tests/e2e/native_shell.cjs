#!/usr/bin/env node
// GitHub #1312 plan 3.3: the packaged macOS app's native shell. Unpacks a release zip into a
// temporary folder, starts the bundle on a temporary HOME, and checks that the window opens titled
// "AgentConductor" where its saved frame says, that the bundle names this release's version, and that
// Quit leaves no process behind. Run on request only (D3), with every AgentConductor quit (D9):
//   node tests/e2e/native_shell.cjs <agentconductor-aarch64-apple-darwin-*.zip>
// Quit goes through the app's own menu command (D8), so the first run asks for Automation permission;
// window titles need Screen Recording permission for the terminal.
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync, spawn} = require('node:child_process');

const repoRoot = path.resolve(__dirname, '../..');
const DOMAIN = 'dev.agentconductor.desktop', FRAME = 'NSWindow Frame AgentConductorMain';
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const run = (file, args, options) => execFileSync(file, args, {encoding: 'utf8', ...options}).trim();
const quiet = (file, args, options) => { try { return run(file, args, {stdio: ['ignore', 'pipe', 'ignore'], ...options}); } catch { return ''; } };

const version = () => {
  const cargo = /^version = "([^"]+)"/m.exec(fs.readFileSync(path.join(repoRoot, 'Cargo.toml'), 'utf8'))[1];
  return `${cargo}.${fs.readFileSync(path.join(repoRoot, 'hotfix.txt'), 'utf8').trim() || 0}`;
};

// Running processes whose command line contains `needle`, as "pid command" lines.
const processes = needle => quiet('pgrep', ['-fl', needle]).split('\n').filter(Boolean);

function findApp(dir) {
  for (const entry of fs.readdirSync(dir, {withFileTypes: true})) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory() && entry.name === 'AgentConductor.app') return full;
    if (entry.isDirectory()) { const found = findApp(full); if (found) return found; }
  }
  return null;
}

async function main() {
  if (process.platform !== 'darwin') throw Error('the native shell check is macOS only');
  const zip = process.argv[2];
  if (!zip || !fs.existsSync(zip)) throw Error('usage: node tests/e2e/native_shell.cjs <release zip>');
  // D9: never touch a running AgentConductor, the user's own app included; ask to quit it instead.
  const running = [...processes('AgentConductor.app/Contents/MacOS/'), ...quiet('pgrep', ['-xl', 'agentconductor']).split('\n').filter(Boolean)];
  if (running.length) throw Error(`quit AgentConductor first; running:\n${[...new Set(running)].join('\n')}`);

  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-native-shell-'));
  const home = path.join(temp, 'home');
  fs.mkdirSync(home);
  const env = {...process.env, HOME: home};
  const checks = [], check = (name, ok, detail) => { checks.push({name, ok: !!ok, detail}); console.log(`${ok ? 'ok  ' : 'FAIL'} ${name}: ${detail}`); };
  // The saved frame lives in the app's user defaults; back it up and put it back afterwards.
  const saved = quiet('defaults', ['read', DOMAIN, FRAME], {env});
  let child = null;
  try {
    run('ditto', ['-x', '-k', zip, path.join(temp, 'unpacked')]);
    const app = findApp(path.join(temp, 'unpacked'));
    if (!app) throw Error('the zip holds no AgentConductor.app');
    const plist = path.join(app, 'Contents/Info.plist');
    const bundled = run('plutil', ['-extract', 'CFBundleShortVersionString', 'raw', plist]);
    check('bundle version', bundled === version(), `Info.plist ${bundled}, release ${version()}`);

    const screen = JSON.parse(run('osascript', ['-l', 'JavaScript', path.join(__dirname, 'lib/macos_windows.js'), '0'])).screen;
    const want = {x: 120, y: 140, width: 1100, height: 760};
    run('defaults', ['write', DOMAIN, FRAME, `${want.x} ${want.y} ${want.width} ${want.height} ${screen.x} ${screen.y} ${screen.width} ${screen.height} `], {env});

    child = spawn(path.join(app, 'Contents/MacOS/agentconductor'), [], {env, detached: true, stdio: 'ignore'});
    let windows = [];
    for (let end = Date.now() + 30000; Date.now() < end; await sleep(500)) {
      windows = JSON.parse(run('osascript', ['-l', 'JavaScript', path.join(__dirname, 'lib/macos_windows.js'), String(child.pid)])).windows.filter(w => w.layer === 0);
      if (windows.length) break;
    }
    check('window opened', windows.length === 1, `${windows.length} window(s) of pid ${child.pid}`);
    const window = windows[0];
    if (window) {
      check('window title', window.title === 'AgentConductor', window.title ? JSON.stringify(window.title) : 'empty: grant Screen Recording to this terminal');
      // AppKit keeps frames bottom-up; CoreGraphics reports them top-down.
      const b = window.bounds, top = screen.height - want.y - want.height;
      const near = (a, c) => Math.abs(a - c) <= 2;
      check('frame restored', near(b.X, want.x) && near(b.Y, top) && near(b.Width, want.width) && near(b.Height, want.height),
        `got ${b.X},${b.Y} ${b.Width}x${b.Height}; saved ${want.x},${top} ${want.width}x${want.height}`);
    }

    // D8: the real Quit, as the menu sends it.
    run('osascript', ['-e', `tell application ${JSON.stringify(app)} to quit`]);
    let left = [];
    for (let end = Date.now() + 15000; Date.now() < end; await sleep(500)) if (!(left = processes(temp)).length) break;
    check('quit leaves no process', !left.length, left.length ? left.join('; ') : 'none left');
  } finally {
    for (const pid of processes(temp).map(line => Number(line.split(' ')[0]))) try { process.kill(pid, 'SIGKILL'); } catch {}
    if (saved) run('defaults', ['write', DOMAIN, FRAME, saved], {env});
    else quiet('defaults', ['delete', DOMAIN, FRAME], {env});
    fs.rmSync(temp, {recursive: true, force: true});
  }

  const dir = path.join(repoRoot, 'target/e2e-report', `${version()}-darwin`);
  fs.mkdirSync(dir, {recursive: true});
  const failed = checks.filter(c => !c.ok);
  const report = {version: version(), zip: path.basename(zip), os: `darwin ${os.release()}`, result: failed.length ? 'failed' : 'passed', checks};
  fs.writeFileSync(path.join(dir, 'native-shell.json'), JSON.stringify(report, null, 2));
  console.log(`${report.result}: ${checks.length - failed.length}/${checks.length} checks · ${path.join(dir, 'native-shell.json')}`);
  if (failed.length) process.exitCode = 1;
}

main().catch(error => { console.error(error.message); process.exitCode = 1; });
