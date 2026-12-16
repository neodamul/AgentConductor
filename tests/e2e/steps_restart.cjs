// GitHub #1317 S9: the app closes while a run is running; on the next start the Agent Room offers
// to recover the interrupted run, and after recovery the run resumes and merges.
const fs = require('node:fs'), path = require('node:path');
const helpers = () => require('./steps.cjs');

// A crash, as far as the run can tell: every process the newest run recorded as live is killed
// (its coordinator and each agent's process group), so nothing finishes the run.
function crash(context) {
  const root = path.join(context.work, 'home', '.agentconductor', 'desktop');
  const run = fs.readdirSync(root).filter(n => n.startsWith('run-')).map(n => path.join(root, n))
    .sort((a, b) => fs.statSync(b).mtimeMs - fs.statSync(a).mtimeMs)[0];
  const owners = [], walk = dir => { for (const e of fs.readdirSync(dir, {withFileTypes: true})) { const f = path.join(dir, e.name); if (e.isDirectory()) walk(f); else if (e.name === 'owner.json') owners.push(JSON.parse(fs.readFileSync(f, 'utf8'))); } };
  walk(run);
  const live = owners.filter(o => o.phase !== 'terminal');
  const kill = pid => { try { if (process.platform === 'win32') require('node:child_process').execFileSync('taskkill', ['/T', '/F', '/PID', String(pid)], {stdio: 'ignore'}); else process.kill(pid, 'SIGKILL'); } catch {} };
  for (const o of live) { if (o.process_group && process.platform !== 'win32') kill(-o.process_group); if (o.pid) kill(o.pid); }
  for (const pid of new Set(live.map(o => o.coordinator_pid).filter(Boolean))) kill(pid);
  return live.length;
}

async function runState(context, wanted, ms = 60000) {
  for (let end = Date.now() + ms, state; !wanted.includes(state = (await context.state()).run_state);) {
    if (Date.now() > end) throw Error(`run state stayed ${state}, wanted ${wanted.join(' or ')}`);
    await new Promise(resolve => setTimeout(resolve, 200));
  }
}

async function room(p) {
  if (!await p.run(`return document.body.classList.contains('on-run');`)) await p.click('start-tab-tasks', 'step 4 tab opens the Agent Room');
  await p.until(`document.body.classList.contains('on-run')`, 'Agent Room shown');
}

const steps = [
  {
    name: 'restart-mid-run',
    title: 'S9: resume the stopped run, then crash it: its recorded processes are killed mid-task',
    async run(context) {
      const p = context.page;
      await helpers().dismissAbout(p);
      // goal10-sessions left this run stopped, with the mock holding each task for 12 s.
      await room(p);
      for (let attempt = 0; (await context.state()).run_state === 'stopped'; attempt++) {
        if (attempt === 10) throw Error(`Resume refused: ${await p.text('notice')}`);
        await p.until(`!q('resume').disabled`, 'Resume offered', 60000);
        await p.click('resume', 'Resume');
        await new Promise(resolve => setTimeout(resolve, 3000));
      }
      await runState(context, ['running']);
      await new Promise(resolve => setTimeout(resolve, 2000));
      const killed = crash(context);
      if (!killed) throw Error('no live run process to kill');
      return `crashed with ${killed} live process record(s)`;
    },
  },
  {
    name: 'recover',
    title: 'S9: the reopened app offers Recover for the interrupted run; recover, resume and merge',
    async run(context) {
      const {dismissAbout, review} = helpers();
      const p = context.page;
      await dismissAbout(p);
      await room(p);
      try { await p.until(`visible(q('recover')) && !q('recover').disabled`, 'Recover offered', 60000); }
      catch (error) { throw Error(`${error.message}; run state ${(await context.state()).run_state}: ${await p.text('notice')}`); }
      await p.click('recover', 'Recover the interrupted run');
      await p.until(`q('decision-dialog').open`, 'recover asks to confirm');
      await p.click('dialog-confirm', 'confirm recovery');
      await p.until(`!visible(q('recover')) || q('recover').disabled`, 'recovered', 60000);
      for (let attempt = 0; !['running', 'waiting_approval'].includes((await context.state()).run_state); attempt++) {
        if (attempt === 10) throw Error(`Resume refused: ${await p.text('notice')}`);
        await p.until(`!q('resume').disabled`, 'Resume offered', 60000);
        await p.click('resume', 'Resume');
        await new Promise(resolve => setTimeout(resolve, 3000));
      }
      await runState(context, ['waiting_approval'], 180000);
      await p.until(`visible(q('review-primary'))`, 'review shown', 60000);
      await review(p, context, {'two.txt': /implemented\n$/});
      return 'recovered, resumed and merged';
    },
  },
];

module.exports = {steps};
