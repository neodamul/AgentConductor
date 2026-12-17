// GitHub #1312: starts `agentconductor ui-harness` on an isolated home and stops it again.
const {spawn} = require('node:child_process');
const crypto = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');

// Every per-user location points into the run folder, so the user's workspaces and settings are untouched.
// The temporary folder too: session and workspace leases live there (src/leases/file.rs), and they
// must be saved and restored with the checkpoints and never meet the user's running app.
function environment(work, extra = {}) {
  const home = path.join(work, 'home'), tmp = path.join(work, 'tmp');
  for (const dir of ['', 'AppData/Roaming', 'AppData/Local']) fs.mkdirSync(path.join(home, dir), {recursive: true});
  fs.mkdirSync(tmp, {recursive: true});
  return {...process.env, HOME: home, USERPROFILE: home, APPDATA: path.join(home, 'AppData/Roaming'),
    LOCALAPPDATA: path.join(home, 'AppData/Local'), XDG_CONFIG_HOME: path.join(home, '.config'),
    TMPDIR: tmp, TMP: tmp, TEMP: tmp, ...extra};
}

async function start(binary, work, extra) {
  const token = crypto.randomBytes(16).toString('hex');
  const log = fs.openSync(path.join(work, 'harness.log'), 'a');
  // The app's own default workspace (src/desktop.rs), so it is managed like a real one and stays listed
  // when another workspace is created.
  const child = spawn(binary, ['ui-harness', path.join(work, 'home', '.agentconductor', 'desktop'), '0', token],
    // Started in the run folder: a fixture CLI the app runs without a task folder writes beside it.
    {cwd: work, env: environment(work, extra), stdio: ['ignore', 'pipe', log]});
  const url = await new Promise((resolve, reject) => {
    let seen = '';
    const timer = setTimeout(() => reject(Error('harness did not start: ' + seen)), 30000);
    child.stdout.on('data', chunk => {
      seen += chunk;
      const match = /listening (http:\/\/\S+)/.exec(seen);
      if (match) { clearTimeout(timer); resolve(match[1]); }
    });
    child.on('exit', code => {
      clearTimeout(timer);
      const said = fs.readFileSync(path.join(work, 'harness.log'), 'utf8').trim().split('\n').slice(-3).join(' | ');
      reject(Error(`harness exited ${code}: ${said || seen} (built without --features e2e?)`));
    });
  });
  const origin = new URL(url).origin;
  return {
    url, token,
    async state() { return (await fetch(origin + '/state', {headers: {'x-ac-token': token}})).json(); },
    async stop() {
      if (child.exitCode !== null || child.signalCode !== null) return; // exited, or killed by a signal (a crash step)
      const exited = new Promise(resolve => child.once('exit', resolve));
      try { await fetch(origin + '/shutdown', {method: 'POST', headers: {'x-ac-token': token}}); } catch {}
      const timer = setTimeout(() => child.kill('SIGKILL'), 5000);
      await exited;
      clearTimeout(timer);
      fs.closeSync(log);
    },
  };
}

module.exports = {start, environment};
