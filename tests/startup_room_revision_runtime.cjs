// Startup actions sent from the Agent Room (the Agents rail stays usable there) must carry the
// current startup revision; before the fix only the first one did, then every save was refused
// with "refresh before acting" because the startup snapshot stopped refreshing on the run screen.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-room-revision-'));
  const page = path.join(dir, 'app.html');
  let browser;
  try {
    execFileSync(process.execPath, ['tests/ui_sim/build.cjs', process.cwd(), page]);
    browser = await launch(findChrome(), {width: 1280, height: 900});
    await browser.goto(pathToFileURL(page).href);
    const result = await browser.eval(`(async () => {
      const q = id => document.getElementById(id), wait = ms => new Promise(r => setTimeout(r, ms));
      const until = async (f, name) => { const end = Date.now() + 10000; while (!f()) { if (Date.now() > end) throw Error(name + ' | ' + q('start-notice').textContent); await wait(50); } };
      let revision = 1;
      SIM.reply.save_profiles = p => {
        if (p.revision !== SIM.home.revision) throw Error('startup state changed since review; refresh before acting');
        SIM.home.config = {...SIM.home.config, profiles: p.profiles};
        SIM.home.revision = 'r' + (++revision);
        return {config: SIM.home.config};
      };
      SIM.reply.open_run = () => ({opened: true, run: '/tmp/sim-run'});
      if (q('about-dialog')?.open) q('about-start').click();
      await until(() => !q('start-save').disabled || q('start-new-workspace').open, 'startup ready');
      if (q('start-new-workspace').open) q('start-new-workspace').close();
      q('start-open').click();
      await until(() => document.body.classList.contains('on-run'), 'Room open');
      const saves = [];
      for (const args of [['--one'], ['--two']]) {
        q('rail-tab-agents').click();
        await until(() => [...document.querySelectorAll('.startup-profile[data-agent="codex"]')].some(e => e.offsetParent), 'agent card');
        const card = [...document.querySelectorAll('.startup-profile[data-agent="codex"]')].find(e => e.offsetParent);
        [...card.querySelectorAll('button')].find(b => b.textContent.includes(acMessage('startup.edit'))).click();
        await until(() => q('start-agent-dialog').open, 'agent dialog');
        q('start-args').value = JSON.stringify(args); q('start-args').dispatchEvent(new Event('input', {bubbles: true}));
        q('start-agent-apply').click();
        await until(() => !q('start-agent-dialog').open || q('start-notice').textContent.includes('refresh before acting'), 'save answered');
        saves.push(!q('start-agent-dialog').open);
        if (q('start-agent-dialog').open) q('start-agent-dialog').close();
        await wait(300);
      }
      return saves;
    })()`);
    assert.deepEqual(result, [true, true], 'both agent saves from the Room are accepted');
    console.log('Startup actions from the Room carry the current revision');
  } finally {
    if (browser) await browser.close();
    fs.rmSync(dir, {recursive: true, force: true});
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
