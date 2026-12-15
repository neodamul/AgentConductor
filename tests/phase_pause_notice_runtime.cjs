const assert = require('node:assert/strict');
const fs = require('node:fs'), os = require('node:os'), path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-phase-pause-'));
  let browser;
  try {
    const file = path.join(dir, 'app.html');
    execFileSync(process.execPath, ['tests/ui_sim/build.cjs', process.cwd(), file]);
    browser = await launch(findChrome(), {width: 960, height: 640});
    await browser.goto(pathToFileURL(file).href);
    const result = await browser.eval(`(async () => {
      const q = id => document.getElementById(id);
      const until = async (check, name) => {
        for (let i = 0; i < 180; i++) {
          if (check()) return;
          await wait(35);
        }
        throw Error(name);
      };
      const reason = 'Amendment refused.\\n' + 'C:/workspace/'.repeat(60) + '<b>rule details</b>';
      const refresh = () => document.dispatchEvent(new Event('visibilitychange'));
      SIM.home.run_available = true;
      SIM.home.run_state = 'running';
      SIM.room.report.state = 'failed';
      SIM.room.phase_automation_pause = {reason};
      refresh();
      await until(() => !q('start-tab-tasks').disabled, 'Run steps available');
      q('start-tab-tasks').click();
      const note = q('composer-note');
      await until(() => !q('run-screen').hidden && document.querySelector('.final-step .session-choice'), 'Room renders task and coordinator views');
      const inspect = () => {
        const banner = q('phase-pause-notice');
        const field = q('feedback');
        if (!banner?.getClientRects().length) return {visible: false, hint: note.textContent};
        const box = banner.getBoundingClientRect();
        const input = field.getBoundingClientRect();
        return {
          visible: true, hint: note.textContent,
          above: box.bottom <= input.top, fullWidth: Math.abs(box.width - input.width) <= 1,
          wraps: banner.scrollWidth <= banner.clientWidth + 1,
          scrolls: banner.scrollHeight > banner.clientHeight,
          textOnly: banner.textContent.includes(reason) && !banner.querySelector('b'),
          preservesNewlines: ['pre-wrap', 'pre-line'].includes(getComputedStyle(banner).whiteSpace),
          footerFits: q('send-feedback').getBoundingClientRect().bottom <= innerHeight
        };
      };
      const looks = [];
      for (const theme of ['light', 'dark']) {
        document.documentElement.dataset.theme = theme;
        looks.push(inspect());
      }
      document.querySelector('.final-step .session-choice').click();
      const coordinator = inspect();
      const coordinatorHint = acMessage('room.composer_note_coordinator');
      SIM.room.report.state = 'waiting_approval';
      SIM.room.report.tasks.forEach(task => task.status = 'completed');
      SIM.room.report.candidate = {commit: 'abcdef123456'};
      refresh();
      await until(() => document.querySelector('.room-card.review-only'), 'Approval footer replaces composer');
      const reviewNotice = !!q('phase-pause-notice')?.getClientRects().length;

      SIM.room.report.state = 'running';
      refresh();
      await until(() => q('run-state').textContent === acMessage('room.running'), 'Room shows running');
      return {looks, coordinator, coordinatorHint, reviewNotice, resumed: q('phase-pause-notice')?.hidden};
    })()`);
    for (const row of [...result.looks, result.coordinator]) {
      assert.ok(row.visible, 'pause reason appears in its own notice');
      assert.ok(row.above && row.fullWidth && row.wraps && row.scrolls, 'notice wraps and scrolls above the input');
      assert.ok(row.textOnly && row.preservesNewlines, 'reason is intact plain text');
      assert.ok(row.footerFits && !row.hint.includes('Amendment refused'), 'feedback controls and normal hint remain visible');
    }
    assert.equal(result.coordinator.hint, result.coordinatorHint);
    assert.ok(result.reviewNotice, 'pause reason stays visible in the approval-only view');
    assert.ok(result.resumed, 'notice disappears when execution resumes');
    console.log('Phase pause notice fits in both themes and preserves task and coordinator hints.');
  } finally {
    if (browser) await browser.close();
    fs.rmSync(dir, {recursive: true, force: true});
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
