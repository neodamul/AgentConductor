// GitHub #1322: until the Agent Room has its first snapshot, Stop, Resume, Recover and Send feedback
// stay disabled; before the fix they were enabled and a click threw on the missing snapshot.
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-room-controls-'));
  const page = path.join(dir, 'app.html');
  let browser;
  try {
    execFileSync(process.execPath, ['tests/ui_sim/build.cjs', process.cwd(), page]);
    browser = await launch(findChrome(), {width: 1280, height: 900});
    await browser.goto(pathToFileURL(page).href);
    const ids = ['stop', 'resume', 'recover', 'send-feedback'];
    const before = await browser.eval(`(() => {
      document.getElementById('startup-screen').hidden = true;
      document.getElementById('run-screen').hidden = false;
      document.body.classList.add('on-run');
      return ${JSON.stringify(ids)}.map(id => document.getElementById(id).disabled);
    })()`);
    assert.deepEqual(before, ids.map(() => true), 'Room controls wait for the run');
    await browser.eval(`window.startRoom()`);
    let after = [];
    for (let i = 0; i < 100 && !after.includes(false); i++) {
      await new Promise(resolve => setTimeout(resolve, 50));
      after = await browser.eval(`${JSON.stringify(ids)}.map(id => document.getElementById(id).disabled)`);
    }
    assert.ok(after.includes(false), 'the first snapshot enables the controls that apply');
    console.log('Room controls wait for the first snapshot');
  } finally {
    if (browser) await browser.close();
    fs.rmSync(dir, {recursive: true, force: true});
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
