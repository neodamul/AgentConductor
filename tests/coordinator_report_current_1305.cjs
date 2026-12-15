// GitHub #1305: a coordinator failure the run has moved past is not the current error, and the phase
// handoff card folds to its title.
const fs = require('node:fs'), os = require('node:os'), path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-report-current-'));
  let browser;
  try {
    const app = path.join(dir, 'app.html');
    execFileSync(process.execPath, ['tests/ui_sim/build.cjs', process.cwd(), app]);
    browser = await launch(findChrome(), {width: 1280, height: 900});
    for (const language of ['en', 'ko']) {
      await browser.goto(pathToFileURL(app).href);
      console.log(language, await browser.eval(`(async () => {
        const q = id => document.getElementById(id), wait = ms => new Promise(r => setTimeout(r, ms));
        const until = async (f, label) => { for (let i = 0; i < 250; i++) { if (f()) return; await wait(20); } throw Error(label); };
        const check = (label, ok) => { if (!ok) throw Error(label); };
        await until(() => q('start-name').value === 'sim', 'app ready');
        AC_I18N.set('${language}');
        const now = Date.now();
        SIM.home.run_available = true; SIM.home.run_state = 'running';
        SIM.room.report.tasks.forEach((t, i) => { t.status = 'completed'; t.started_ms = now - 300000 + i; t.finished_ms = now - 200000; });
        SIM.room.verification = {stage: 'test', started_ms: now - 60000};
        const reports = [{seq: 1, at: now - 120000, kind: 'verification_failed', text: 'Two checks failed.'}];
        SIM.reply.coordinator = () => ({history: [], judgments: [], reports, stdout: '', stderr: ''});
        await until(() => !q('start-tab-tasks').disabled, 'Tasks available');
        q('start-tab-tasks').click();
        await until(() => document.querySelector('#sessions .final-step .session-choice'), 'coordinator row');
        document.querySelector('#sessions .final-step .session-choice').click();
        await until(() => !q('phase-handoff').hidden, 'handoff card');
        await until(() => !q('activity-report').hidden, 'report card');
        const card = q('activity-report');
        check('stale report is not the current error', !card.classList.contains('is-error'));
        check('stale report is labelled earlier', q('activity-report-kind').textContent === acMessage('room.activity_report_earlier'));
        check('stale report starts folded', q('activity-report-content').hidden && !q('activity-report-summary').hidden);
        q('activity-report-toggle').click();
        check('stale report opens on request', !q('activity-report-content').hidden);
        const toggle = q('phase-handoff-toggle');
        check('handoff open by default', toggle.getAttribute('aria-expanded') === 'true' && !q('phase-handoff-detail').hidden);
        toggle.click();
        check('handoff folds to its title', toggle.getAttribute('aria-expanded') === 'false' && q('phase-handoff-detail').hidden
          && !!q('phase-handoff-title').textContent && toggle.getAttribute('aria-label') === acMessage('room.phase_handoff_expand'));
        toggle.click();
        check('handoff opens again', !q('phase-handoff-detail').hidden);
        // A failure after the current attempt started is still the current error.
        reports.push({seq: 2, at: now, kind: 'verification_failed', text: 'Integration test failed.'});
        await until(() => card.classList.contains('is-error'), 'fresh failure is current');
        check('fresh failure keeps its kind', q('activity-report-kind').textContent === acMessage('room.activity_report_failed'));
        return 'stale report history, fresh failure and handoff fold passed';
      })()`));
    }
  } finally {
    if (browser) await browser.close();
    fs.rmSync(dir, {recursive: true, force: true});
  }
})().catch(e => { console.error(e); process.exitCode = 1; });
