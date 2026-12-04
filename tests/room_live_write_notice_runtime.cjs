const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');
const fixture = require('./coordinator_activity_fixture.cjs');

async function main() {
  const chrome = findChrome();
  if (!chrome) {
    if (process.env.CI) throw Error('Chrome is required for Room notice checks');
    return console.log('Room notice check skipped: Chrome absent');
  }
  const dir = fs.mkdtempSync(path.join(os.tmpdir(),'ac-room-notice-'));
  let browser;
  try {
    const app = path.join(dir,'app.html');
    execFileSync(process.execPath,['tests/ui_sim/build.cjs',process.cwd(),app]);
    browser = await launch(chrome,{width:840,height:900,scale:1});
    const url = pathToFileURL(app).href;
    await browser.goto(url);
    await browser.eval(`sessionStorage.setItem('SIM_PRESET', ${JSON.stringify(fixture + `
      Object.defineProperty(window,'localStorage',{get(){throw new DOMException('Access is denied for this document','SecurityError');}});
      SIM.room.report.direct_workspace=true;
      SIM.room.report.plan.workspace_mode='shared';
      SIM.room.report.plan.tasks[0].paths=['src/first-owned.txt','docs/'+'long-'.repeat(40)+'last-owned.md'];
      SIM.room.activity['task-1']={quiet_ms:49000,tool:{name:'Bash',running_ms:49000},process:'unknown'};
    `)});`);
    await browser.goto(url);
    const waitFor = async (code, label) => {
      for (let i=0;i<125;i++) {
        if (await browser.eval(code)) return;
        await new Promise(r=>setTimeout(r,40));
      }
      throw Error(label);
    };
    const q = id => "document.getElementById('" + id + "')";
    const report = q('activity-report'), toggle = q('activity-report-toggle');
    const notice = q('live-write-notice'), close = q('live-write-dismiss'), changed = q('owned-file-warning');
    await waitFor('!'+q('start-tab-tasks')+'.disabled','Room entry is enabled');
    await browser.eval(q('start-tab-tasks')+'.click()');
    await waitFor('!'+report+'.hidden','report rendered with storage denied');
    await browser.eval(toggle+'.click()');
    assert.equal(await browser.eval(toggle+".getAttribute('aria-expanded')"), 'false', 'storage denial leaves the toggle usable');
    await browser.eval("activityFixture.reports.push({seq:3,at:Date.now(),kind:'review',text:'Replacement report'}); document.dispatchEvent(new Event('visibilitychange'));");
    await waitFor(q('activity-report-summary')+".textContent.includes('Replacement')", 'updated report');
    assert.equal(await browser.eval(toggle+".getAttribute('aria-expanded')"), 'false', 'fold state survives report refresh');
    await browser.eval(toggle+'.click()');
    assert.equal(await browser.eval(toggle+".getAttribute('aria-expanded')"), 'true');
    assert.equal(await browser.eval('!'+notice+'.hidden'), true);
    const footer = documentId => q(documentId)+".closest('footer.statusbar')";
    const activity = q('task-activity'), message = q('live-write-message');
    assert.equal(await browser.eval(footer('live-write-notice')+'=== '+footer('connection')+' && '+footer('task-activity')+'=== '+footer('connection')),true,'both lines are in the connection footer');
    for (const tab of ['review','logs','knowledge','activity']) {
      await browser.eval(`document.querySelector('[data-tab="${tab}"]').click()`);
      assert.equal(await browser.eval(`!${notice}.hidden&&!${activity}.parentElement.hidden`),true,`footer statuses persist in ${tab}`);
    }
    const placement = await browser.eval(`[ ${q('connection')},${activity},${message} ].map(e=>e.getBoundingClientRect().left)`);
    assert.ok(placement[0]<placement[1] && placement[1]<placement[2], 'connection followed by tool and direct-write status');
    assert.match(await browser.eval(activity+'.title'), /Bash/);
    assert.match(await browser.eval(message+'.title'), /first-owned.*last-owned/);
    const measured = await browser.eval(`(() => {
      const e=${message}, css=getComputedStyle(e);
      return {wrap:css.whiteSpace,clip:css.textOverflow,wide:e.scrollWidth>e.clientWidth};
    })()`);
    assert.deepEqual(measured,{wrap:'nowrap',clip:'ellipsis',wide:true});
    await browser.viewport(640,900);
    const edges = await browser.eval(`(() => {
      const footer=${footer('connection')};
      const content=[${activity},${message},${close}].map(e=>e.getBoundingClientRect());
      const boundary=footer.getBoundingClientRect();
      return content.every(r=>r.width>0&&r.right<=boundary.right&&r.top>=boundary.top&&r.bottom<=boundary.bottom);
    })()`);
    assert.equal(edges,true,'both texts and the dismiss control fit the 640px footer');
    await browser.tab();
    await browser.eval(message+'.focus()');
    assert.match(await browser.eval(`getComputedStyle(${notice},'::after').content`), /last-owned/);
    await browser.eval(close+'.focus();'+close+'.click()');
    assert.equal(await browser.eval(notice+'.hidden'), true);
    assert.equal(await browser.eval('document.activeElement==='+q('connection')), true, 'dismiss returns focus to the footer connection');
    await browser.eval("activityFixture.reports.push({seq:4,at:Date.now(),kind:'review',text:'After dismissal'}); document.dispatchEvent(new Event('visibilitychange'));");
    await waitFor(q('activity-report-summary')+".textContent.includes('After dismissal')",'activity refreshes after dismissal');
    assert.equal(await browser.eval(q('notice')+".textContent.includes('Access is denied')"), false, 'no storage error reaches the Room');
    assert.equal(await browser.eval(notice+'.hidden'), true, 'notice stays dismissed');
    await browser.eval("SIM.room.owned_changes=['outside-edit.txt']; document.dispatchEvent(new Event('visibilitychange'));");
    await waitFor('!'+changed+'.hidden&&'+changed+".textContent.includes('outside-edit.txt')",'real edit warning survives dismissal');
    assert.equal(await browser.eval(notice+'.hidden'), true);
    await browser.eval("SIM.room.owned_changes=[]; SIM.room.run_dir='/tmp/sim-other-run'; document.dispatchEvent(new Event('visibilitychange'));");
    await waitFor('!'+notice+'.hidden','another direct-write run shows its own notice');
    await browser.eval("SIM.room.report.state='stopped'; document.dispatchEvent(new Event('visibilitychange'));");
    await waitFor(notice+'.hidden&&'+activity+".textContent===''", 'transient status clears when the run stops');
    console.log('Room footer: placement, full text, keyboard disclosure and lifecycle passed');
  } finally {
    try { await browser?.close(); } finally { fs.rmSync(dir,{recursive:true,force:true,maxRetries:10,retryDelay:100}); }
  }
}
main().catch(error=>{console.error(error);process.exitCode=1;});
