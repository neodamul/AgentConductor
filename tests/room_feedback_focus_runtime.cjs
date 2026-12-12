const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome,launch} = require('./design_parity/cdp.cjs');

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-feedback-focus-'));
  const page = path.join(dir, 'app.html');
  let browser;
  try {
    execFileSync(process.execPath, ['tests/ui_sim/build.cjs', process.cwd(), page]);
    browser = await launch(findChrome(), {width:840, height:892});
    await browser.goto(pathToFileURL(page).href);
    await browser.eval(`(() => {
      document.getElementById('startup-screen').hidden = true;
      document.getElementById('run-screen').hidden = false;
      document.body.classList.add('on-run');
      window.startRoom();
    })()`);
    await browser.tab();
    for (const theme of ['light','dark']) {
      const focus = await browser.eval(`(() => {
        document.documentElement.dataset.theme = '${theme}';
        const field = document.getElementById('feedback');
        field.focus();
        const css = getComputedStyle(field);
        return [document.activeElement === field,field.matches(':focus-visible'),css.outlineStyle,parseFloat(css.outlineWidth)];
      })()`);
      assert.deepEqual(focus,[true,true,'solid',2],`visible Room feedback focus in ${theme}`);
    }
    console.log('Room feedback keyboard focus passed in both themes');
  } finally {
    if (browser) await browser.close();
    fs.rmSync(dir, {recursive:true, force:true});
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
