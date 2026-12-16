// GitHub #1317 S4: tool requests. A Claude agent in full access whose CLI refuses a Bash call
// (tests/support/claude_policy_agent.rs) leaves a pending request: the operator allows it once, the
// rerun is refused again, and that request is refreshed and then denied.
const fixtures = require('./fixtures.cjs');
const helpers = () => require('./steps.cjs');
const BUSY = require('../../src/ui/messages/en.json')['native.another_ui_action_is_still_running'];

// Decides the newest request that offers `label`, through its confirmation dialog.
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
  // A decision is offered while another Room action (such as a quota refresh) still runs; the
  // controller then refuses it as busy, and the operator tries again.
  for (let attempt = 0; ; attempt++) {
    await p.until(`(b => b && (b.click(), true))(${button})`, `${wanted} offered`, 400000);
    await p.until(`q('decision-dialog').open`, `${wanted} asks to confirm`);
    await p.click('dialog-confirm', `confirm ${wanted}`);
    const refused = await p.until(`!q('notice').hidden && q('notice').classList.contains('error') && text(q('notice'))`, `${wanted} ended`, 5000).catch(() => '');
    if (!refused) return;
    if (!refused.includes(BUSY) || attempt === 60) throw Error(`${wanted} refused: ${refused}`);
    await new Promise(resolve => setTimeout(resolve, 5000));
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
      await plan(p);
      await p.choose('start-task-0-agent', 'claude-e2e');
      await p.click('start-edit', 'Save plan edits');
      await p.until(`q('start-edit').disabled`, 'agent change saved', 30000);
      await p.click('start-run', 'Approve and run');
      // Allow once reruns the task, whose CLI refuses the call again; that request is refreshed (revoked
      // and raised fresh), and the fresh one is denied.
      for (const [label, wanted] of [['room.review_allow', 'Allow once'], ['room.refresh', 'Refresh'], ['room.deny', 'Deny']]) {
        await decide(p, label, wanted);
        await new Promise(resolve => setTimeout(resolve, 3000));
      }
      return `requests: ${await p.run(`return [...document.querySelectorAll('#tool-requests .tool-request strong')].map(text).join('; ');`)}`;
    },
  },
];

module.exports = {steps};
