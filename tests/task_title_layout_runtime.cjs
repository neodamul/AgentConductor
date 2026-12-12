const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome,launch} = require('./design_parity/cdp.cjs');

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-task-title-'));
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
    await browser.eval(`(async () => {
      for (let i=0;i<100;i++) {
        if (document.querySelectorAll('#sessions .outline-task-heading').length>=3) return;
        await new Promise(resolve=>setTimeout(resolve,20));
      }
      throw Error('Task rail did not render');
    })()`);
    for (const width of [640,840,1280]) {
      await browser.viewport(width,892);
      for (const theme of ['light','dark']) {
        const titles = await browser.eval(`(() => {
          document.documentElement.dataset.theme = '${theme}';
          return Array.from(document.querySelectorAll('#sessions .outline-task-heading'), heading => {
            const title = heading.querySelector('strong');
            const badge = heading.querySelector('.outline-state-badge');
            return [title.scrollWidth <= title.clientWidth,
              title.scrollHeight <= title.clientHeight + 1,
              badge.getBoundingClientRect().right <= heading.getBoundingClientRect().right + 1,
              !!heading.closest('button').title];
          });
        })()`);
        assert.equal(titles.length >= 3,true);
        assert.deepEqual(titles.slice(0,3),Array.from({length:3},()=>[true,true,true,true]),`task titles fit in ${theme} at ${width}px with status badges and full tooltips`);
      }
    }
    console.log('Phase·Task titles fit in both themes at 640, 840 and 1280 pixels');
  } finally {
    if (browser) await browser.close();
    fs.rmSync(dir, {recursive:true, force:true});
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
