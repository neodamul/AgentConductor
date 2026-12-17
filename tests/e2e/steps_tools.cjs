// GitHub #1317 S4: tool requests. A Claude agent in full access whose CLI refuses a Bash call
// (tests/support/claude_policy_agent.rs) leaves a pending request: the operator allows it once, the
// rerun is refused again, and that request is refreshed and then denied.
const fs = require('node:fs');
const path = require('node:path');
const fixtures = require('./fixtures.cjs');
const helpers = () => require('./steps.cjs');

// Decides the newest request that offers `label` from the inspector's request list, through its
// confirmation dialog. After a decision the Room can stay busy for minutes while the coordinator
// re-checks the request, so the buttons get a long wait.
async function decide(p, label, wanted) {
  // The Room must have loaded the request first: the inline decision bar shows it.
  await p.until(`visible(q('tool-decision')) || visible(q('tool-requests'))`, 'tool request shown', 400000);
  // One click: the switch toggles, so a retried click would close the inspector again.
  if (!await p.run(`return visible(q('tool-requests'));`)) await p.run(`[...document.querySelectorAll('.inspector-switch')].find(visible).click(); return true;`);
  await p.until(`visible(q('tool-requests'))`, 'tool request list', 30000);
  const button = `[...document.querySelectorAll('#tool-requests .tool-request')].reverse().map(r => [...r.querySelectorAll('button')].find(b => text(b) === acMessage(${JSON.stringify(label)}) && !b.disabled)).find(Boolean)`;
  // GitHub #1331 holds the automatic quota refresh while a decision is confirmed, but a refresh the
  // Room started on opening can still be running: that one busy refusal is retried and counted.
  for (let busy = 0; ; busy++) {
    await p.until(`(b => b && (b.click(), true))(${button})`, `${wanted} offered`, 400000);
    await p.until(`q('decision-dialog').open`, `${wanted} asks to confirm`);
    await p.click('dialog-confirm', `confirm ${wanted}`);
    const refused = await p.until(`!q('notice').hidden && q('notice').classList.contains('error') && text(q('notice'))`, `${wanted} ended`, 5000).catch(() => '');
    if (!refused) return busy;
    if (busy === 5 || !refused.includes(await p.run(`return acMessage('native.another_ui_action_is_still_running');`))) throw Error(`${wanted} refused: ${refused}`);
    await new Promise(resolve => setTimeout(resolve, 3000));
  }
}

// Adds a Claude agent in full access (callback unchecked) running the given fixture CLI.
async function addClaude(p, id, executable) {
  await p.click('start-add', 'Add agent');
  await p.until(`q('start-agent-dialog').open`, 'agent dialog open');
  await p.choose('start-provider', 'claude');
  await p.fill('start-agent-id', id);
  await p.until(`q('start-args').value.trim().startsWith('[')`, 'Claude arguments filled', 30000);
  await p.run(`q('start-read-only-details').open = true; if (q('start-claude-callback').checked) q('start-claude-callback').click(); return true;`);
  await p.fill('start-executable', executable);
  await p.click('start-agent-apply', `save agent ${id}`);
  await p.until(`!q('start-agent-dialog').open`, `agent ${id} saved`);
}

const steps = [
  {
    name: 'tool-requests',
    title: 'S4: a refused call becomes a request; allow it once, refresh and deny the next',
    async run(context) {
      const {dismissAbout, editAgent, newGoal, plan} = helpers();
      const p = context.page;
      await dismissAbout(p);
      const claude = fixtures.compiled(context, 'tests/support/claude_policy_agent.rs', 'claude');
      await editAgent(p, 'mock', ['task']);
      await addClaude(p, 'claude-e2e', claude);
      // The S8 coordinator-request Goal failed; while its repair is still settling New Goal stays
      // disabled, and its objective is replaced instead.
      if (!await p.run(`return visible(q('start-new-goal'));`)) await p.click('start-tab-workspace', 'step 1 tab');
      if (await p.run(`return !q('start-new-goal').disabled;`)) await newGoal(p, 'Write the files; one task needs a refused tool');
      else {
        await p.fill('start-goal', 'Write the files; one task needs a refused tool');
        await p.click('start-save', 'Save and go to step 2');
      }
      // That repair holds the repository lease while it settles; planning waits for it.
      for (let end = Date.now() + 300000; (await context.state()).repository_busy;) {
        if (Date.now() > end) throw Error('the repository stayed busy');
        await new Promise(resolve => setTimeout(resolve, 500));
      }
      await plan(p);
      await p.choose('start-task-0-agent', 'claude-e2e');
      await p.click('start-edit', 'Save plan edits');
      await p.until(`q('start-edit').disabled`, 'agent change saved', 30000);
      await p.click('start-run', 'Approve and run');
      // Allow once reruns the task, whose CLI refuses the call again; that request is refreshed (revoked
      // and raised fresh), and the fresh one is denied.
      let busy = 0;
      for (const [label, wanted] of [['room.review_allow', 'Allow once'], ['room.refresh', 'Refresh'], ['room.deny', 'Deny']]) {
        busy += await decide(p, label, wanted);
        await new Promise(resolve => setTimeout(resolve, 3000));
      }
      return `${busy} busy refusal(s) retried; requests: ${await p.run(`return [...document.querySelectorAll('#tool-requests .tool-request strong')].map(text).join('; ');`)}`;
    },
  },
  {
    name: 'native-callback',
    title: 'S4: a full-access Claude CLI that runs in a weaker mode is refused; switch it to native_callback and resume',
    // The Claude fixture reports its effective permission mode from AC_POLICY_MODE.
    before(context) { context.policyMode = 'default'; },
    async run(context) {
      const {dismissAbout, newGoal, plan} = helpers();
      const p = context.page;
      await dismissAbout(p);
      if (!await p.run(`return visible(q('start-new-goal'));`)) await p.click('start-tab-workspace', 'step 1 tab');
      // The tool-request run stays blocked on its denied request, which keeps New Goal disabled; its
      // objective is replaced instead, as tool-requests does.
      const goal = 'Write the files; Claude runs in a weaker mode than full access';
      if (await p.run(`return !q('start-new-goal').disabled;`)) await newGoal(p, goal);
      else { await p.fill('start-goal', goal); await p.click('start-save', 'Save and go to step 2'); }
      await plan(p);
      await p.choose('start-task-0-agent', 'claude-e2e');
      await p.click('start-edit', 'Save plan edits');
      await p.until(`q('start-edit').disabled`, 'agent change saved', 30000);
      const root = path.join(context.work, 'home/.agentconductor/desktop');
      const names = () => fs.readdirSync(root).filter(n => /^run-[^.]+$/.test(n));
      const before = new Set(names()), fresh = () => names().find(n => !before.has(n));
      await p.click('start-run', 'Approve and run');
      // The refused task blocks the run at once, before the screen moves on to the Room.
      for (let end = Date.now() + 120000; !fresh() || (await context.state()).run_state !== 'blocked';) {
        if (Date.now() > end) throw Error(`the run did not block (${(await context.state()).run_state})`);
        await new Promise(resolve => setTimeout(resolve, 300));
      }
      if (!await p.run(`return document.body.classList.contains('on-run');`)) await p.click('start-tab-tasks', 'step 4 tab opens the Agent Room');
      const button = `[...document.querySelectorAll('#task-notice button')].find(b => visible(b) && text(b) === acMessage('room.notice_native_callback'))`;
      const row = `[...document.querySelectorAll('#sessions .session-choice')].find(b => visible(b) && !b.closest('.final-step') && text(b).includes('one.txt'))`;
      // The notice belongs to the refused task's card; select that task if another one is shown.
      await p.until(`${button} || (document.body.classList.contains('on-run') && (r => r && r.click())(${row}), false)`, 'refusal notice offers native_callback', 60000);
      // The switch resumes through a Room action, which is refused while another Room job holds the
      // slot, and a refused switch leaves the run blocked. The Room starts a quota refresh on opening,
      // so the switch waits until every job of the run has ended a few seconds ago.
      const run_ = path.join(root, fresh());
      const settled = () => {
        const jobs = fs.existsSync(run_) ? fs.readdirSync(run_).filter(n => n.startsWith('coordinator-ui-')).map(n => path.join(run_, n, 'process/owner.json')) : [];
        return jobs.every(f => fs.existsSync(f) && JSON.parse(fs.readFileSync(f, 'utf8')).phase === 'terminal' && Date.now() - fs.statSync(f).mtimeMs > 4000);
      };
      for (let end = Date.now() + 120000; !settled();) {
        if (Date.now() > end) throw Error('a Room job kept running');
        await new Promise(resolve => setTimeout(resolve, 500));
      }
      await p.run(`${button}.click(); return true;`);
      await p.until(`q('decision-dialog').open`, 'native_callback asks to confirm');
      await p.click('dialog-confirm', 'confirm native_callback');
      const refused = await p.until(`!q('notice').hidden && q('notice').classList.contains('error') && text(q('notice'))`, 'switch answered', 5000).catch(() => '');
      if (refused) throw Error(`native_callback refused: ${refused}`);
      const agent = async () => (await context.state()).config.profiles.find(x => x.id === 'claude-e2e')?.permission_mode;
      for (let end = Date.now() + 60000; await agent() !== 'native_callback';) {
        if (Date.now() > end) throw Error(`claude-e2e is ${await agent()}, not native_callback`);
        await new Promise(resolve => setTimeout(resolve, 200));
      }
      // The Room resumes the refused task by itself once the switch is made.
      for (let end = Date.now() + 120000; (await context.state()).run_state === 'blocked';) {
        if (Date.now() > end) throw Error('the run stayed blocked after the switch');
        await new Promise(resolve => setTimeout(resolve, 200));
      }
      await p.until(`!${button}`, 'refusal notice gone', 60000);
      const resumed = (await context.state()).run_state;
      // Later steps start with the usual fixture mode and no run in flight.
      delete context.policyMode;
      if (resumed === 'running' && await p.run(`return visible(q('stop')) && !q('stop').disabled;`)) {
        await p.click('stop', 'Stop the resumed run');
        await p.until(`q('decision-dialog').open`, 'stop asks to confirm');
        if (await p.run(`return visible(q('dialog-reason'));`)) await p.fill('dialog-reason', 'Switch checked.');
        await p.click('dialog-confirm', 'confirm stop');
      }
      return `claude-e2e on native_callback; run resumed (${resumed})`;
    },
  },
];

module.exports = {steps};
