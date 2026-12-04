const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

async function main() {
  const chrome = findChrome();
  if (!chrome) {
    if (process.env.CI) throw Error('Chrome is required for verification row checks');
    return console.log('Verification row check skipped: Chrome absent');
  }
  const root = path.resolve(__dirname, '..');
  const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-verify-rows-'));
  let browser;
  try {
    const page = path.join(temp, 'index.html');
    execFileSync(process.execPath, [path.join(root, 'tests/ui_sim/build.cjs'), root, page]);
    browser = await launch(chrome, {width:640, height:960, scale:1});
    const until = async (expression, name) => {
      for (let i = 0; i < 100; i++) {
        if (await browser.eval(expression)) return;
        await new Promise(r => setTimeout(r, 60));
      }
      throw Error('Timed out: ' + name);
    };
    const description = 'Long verification summary '.repeat(12).trim() + '\n\nCheck all error cases.';
    const command = ['node', '-e', 'console.log("a,b")'];
    await browser.goto(pathToFileURL(page).href);
    await browser.eval(`
      SIM.home.run_available=true;
      SIM.home.run_state='running';
      SIM.room.report.tasks.forEach(t=>t.status='completed');
      SIM.room.report.plan.tasks[0].prompt=${JSON.stringify(description)};
      SIM.room.report.plan.tasks[0].test_command=${JSON.stringify(command)};
    `);
    await until("!document.getElementById('start-tab-tasks').disabled", 'Room entry');
    await browser.eval("document.getElementById('start-tab-tasks').click()");
    await until("document.querySelectorAll('.verify-row').length===3", 'verification rows');
    const query = await browser.eval(`(() => {
      const row = document.querySelector('.verify-row');
      const title = row.querySelector('.t'), toggle = row.querySelector('.verify-toggle');
      return {tag:toggle?.tagName, expanded:toggle?.getAttribute('aria-expanded'),
        icon:toggle?.querySelector('.disclosure')?.getBoundingClientRect().width,
        tooltip:toggle?.querySelector('.disclosure')?.title,
        detail:row.querySelector('.verify-detail')?.hidden, overflow:getComputedStyle(title).textOverflow,
        wraps:getComputedStyle(title).whiteSpace, height:row.getBoundingClientRect().height};
    })()`);
    assert.equal(query.tag, 'BUTTON', 'a test row has a keyboard-operable toggle');
    assert.equal(query.expanded, 'false');
    assert.equal(query.detail, true);
    assert.equal(query.icon, 20);
    assert.match(query.tooltip, /Expand|펼치기/);
    assert.equal(query.overflow, 'ellipsis');
    assert.equal(query.wraps, 'nowrap');
    assert.ok(query.height < 65, 'a collapsed row stays compact at 640px');
    const first = "document.querySelector('.verify-row')";
    const toggle = first + ".querySelector('.verify-toggle')";
    await browser.eval(toggle + '.focus();' + toggle + '.click()');
    assert.deepEqual(await browser.eval(`[...(${first}).querySelector('.verify-detail').children].map(e=>e.textContent)`),
      [description, command.join(' ')]);
    await browser.eval("SIM.room.report.tests=[{task:'task-1',exit_code:0,timed_out:false,duration_ms:4000}]");
    await until(first + "?.querySelector('.verify-pass') != null", 'new test result rendered');
    assert.equal(await browser.eval(toggle + ".getAttribute('aria-expanded')"), 'true');
    assert.equal(await browser.eval('document.activeElement===' + toggle), true, 'keyboard focus survives polling');
    assert.equal(await browser.eval("document.querySelectorAll('.verify-detail:not([hidden])').length"), 1);
    await browser.eval("SIM.room.run_dir='/tmp/sim-next-run'");
    await until("document.querySelectorAll('.verify-detail[hidden]').length===3", 'new run clears old expansion');
    await browser.eval(toggle + '.click();' + toggle + '.click()');
    assert.equal(await browser.eval(toggle + ".getAttribute('aria-expanded')"), 'false');
    await browser.eval(first + ".querySelector('.verify-log').click()");
    assert.equal(await browser.eval("document.querySelector('[data-tab=logs]').getAttribute('aria-selected')"), 'true');
    console.log('640px verification rows: compact summary, details, command, polling, run change and log link passed');
  } finally {
    try { await browser?.close(); } finally { fs.rmSync(temp, {recursive:true, force:true, maxRetries:10, retryDelay:100}); }
  }
}
main().catch(error => {console.error(error); process.exitCode = 1;});
