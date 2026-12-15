// GitHub #1310: a control-request row and its allow/deny row show the tool input, the full text folded.
const fs = require('node:fs'), os = require('node:os'), path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

(async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-tool-input-'));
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
        const now = Date.now(), body = 'x'.repeat(3000);
        const command = "cat > docs/guide.md <<'EOF'\\n" + body + "\\nEOF";
        // A record written before the fix: the serialized input was cut, so it is not valid JSON.
        const clipped = JSON.stringify({command, description: 'Write the guide'}).slice(0, 2048) + '…';
        SIM.home.run_available = true; SIM.home.run_state = 'running';
        SIM.reply.task = p => ({task: SIM.room.report.tasks[p.index], reports: [], coordinator_decisions: [], knowledge: [], step_lessons: [], usage: null, stdout: '', stderr: '',
          events: [{seq: 1, at: now - 2000, kind: 'progress', payload: {type: 'control_request', request_id: 'r1',
            request: {subtype: 'hook_callback', callback_id: 'ac-pre-tool', input: {tool_name: 'Bash', tool_input: {command, description: 'Write the guide'}, tool_use_id: 't1'}}}}],
          decisions: [{seq: 2, decided_ms: now - 1000, tool: 'Bash', input: clipped, allow: true, reason: 'The command only writes the owned guide.'}]});
        await until(() => !q('start-tab-tasks').disabled, 'Tasks available');
        q('start-tab-tasks').click();
        await until(() => q('sessions').querySelector('button'), 'task rows');
        q('sessions').querySelector('button').click();
        await until(() => document.querySelectorAll('#activity .event-detail').length >= 2, 'tool input rows');
        const rows = [...document.querySelectorAll('#activity .event')].filter(e => e.querySelector('.event-detail'));
        for (const row of rows) {
          check('tool line names the command', row.querySelector('.event-text').textContent.includes("Bash(cat > docs/guide.md <<'EOF')"));
          const detail = row.querySelector('.event-detail');
          check('full input starts folded', !detail.open && detail.querySelector('summary').textContent === acMessage('room.tool_input_full'));
          check('full input holds the command body', detail.querySelector('pre').textContent.includes(body.slice(0, 1500)));
        }
        check('request row first', rows[0].querySelector('.event-head').textContent.includes(acMessage('room.tool_request')));
        check('decision row keeps its reason', rows[1].textContent.includes('The command only writes the owned guide.'));
        return 'tool request and decision rows show the command';
      })()`));
    }
  } finally {
    if (browser) await browser.close();
    fs.rmSync(dir, {recursive: true, force: true});
  }
})().catch(e => { console.error(e); process.exitCode = 1; });
