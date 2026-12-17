// GitHub #1317 S4: more Agent Room controls — give a custom agent a manual model list, then on a
// stopped run set a task's model and a resume time, send the coordinator a request, resume and merge.
const fixtures = require('./fixtures.cjs');
const helpers = () => require('./steps.cjs');

async function runState(context, wanted, ms = 60000) {
  for (let end = Date.now() + ms, state; !wanted.includes(state = (await context.state()).run_state);) {
    if (Date.now() > end) throw Error(`run state stayed ${state}, wanted ${wanted.join(' or ')}`);
    await new Promise(resolve => setTimeout(resolve, 200));
  }
}

const steps = [
  {
    name: 'goal9-room-tools',
    title: 'S4: manual model list, then on a stopped run set a model, refresh the quota, resume, merge',
    async run(context) {
      const {dismissAbout, editAgent, newGoal, plan, review} = helpers();
      const p = context.page;
      await dismissAbout(p);
      // {model} lets a custom CLI take the chosen model; without it model selection is refused.
      await editAgent(p, 'mock', ['task-hold', '{model}']);
      // A custom CLI has no model discovery: its Models button takes the model IDs by hand.
      const card = `[...document.querySelectorAll('.startup-profile[data-agent="mock"]')].find(visible)`;
      await p.run(`[...${card}.querySelectorAll('button')].find(b => b.textContent.includes(acMessage('startup.models'))).click(); return true;`);
      await p.until(`q('start-catalog-dialog').open`, 'model list dialog');
      await p.fill('start-catalog-json', 'mock-small\nmock-large');
      // GitHub #1340: a hand-listed ID is offered only after one probe run of it succeeds.
      await p.click('start-catalog-verify', 'Verify models');
      await p.until(`q('start-catalog-checks').querySelectorAll('.catalog-check.ok').length === 2`, 'both model IDs verified', 120000);
      await p.click('start-catalog-apply', 'Save the model list');
      await p.until(`!q('start-catalog-dialog').open`, 'model list saved');
      await newGoal(p, 'Tune the files with chosen models');
      await plan(p);
      await p.click('start-run', 'Approve and run');
      await runState(context, ['running']);
      await p.until(`visible(q('stop')) && !q('stop').disabled`, 'Stop offered', 30000);
      await p.click('stop', 'Stop the run');
      await p.until(`q('decision-dialog').open && visible(q('dialog-reason'))`, 'stop asks for a reason');
      await p.fill('dialog-reason', 'Choosing models first.');
      await p.click('dialog-confirm', 'confirm stop');
      await runState(context, ['stopped']);
      const row = file => `[...document.querySelectorAll('#sessions .session-choice')].find(b => visible(b) && !b.closest('.final-step') && text(b).includes(${JSON.stringify(file)}))`;
      await p.until(row('two.txt'), 'two.txt in the rail');
      await p.run(`${row('two.txt')}.click(); return true;`);
      const toggle = `[...document.querySelectorAll('.inspector-switch')].find(visible)`;
      if (!await p.run(`return visible(q('set-model'));`)) await p.until(`(b => b && (b.click(), true))(${toggle})`, 'title-bar inspector switch');
      await p.until(`text(q('selected-agent')).includes('two.txt') && [...q('model-select').options].some(o => o.value === 'mock-large')`, 'two.txt offers the listed models');
      await p.choose('model-select', 'mock-large');
      await p.click('set-model', 'Set the model');
      // A refused model shows as an error notice once its job ends.
      const refused = await p.until(`!q('notice').hidden && q('notice').classList.contains('error') && text(q('notice'))`, 'model job ended', 8000).catch(() => '');
      if (refused) throw Error(`model refused: ${refused}`);
      // The account quota of the task's agent can be refreshed while the run is not running.
      await p.click('quota-refresh', 'Refresh the agent quota');
      await p.until(`!q('quota-refresh').disabled`, 'quota refreshed', 30000);
      for (let attempt = 0; (await context.state()).run_state === 'stopped'; attempt++) {
        if (attempt === 10) throw Error(`Resume refused: ${await p.text('notice')}`);
        await p.until(`!q('resume').disabled`, 'Resume offered', 60000);
        await p.click('resume', 'Resume');
        await new Promise(resolve => setTimeout(resolve, 3000));
      }
      await runState(context, ['waiting_approval'], 180000);
      await p.until(`visible(q('review-primary'))`, 'review shown', 60000);
      await review(p, context, {'two.txt': /implemented\n$/});
      return 'model list, model, quota, resumed and merged';
    },
  },
  {
    name: 'amendment-undo',
    title: 'S4: the coordinator widens a task while repairing a failed check, the operator undoes the amendment, resumes and merges',
    async run(context) {
      const {dismissAbout, editAgent, newGoal, plan, review} = helpers();
      const p = context.page;
      await dismissAbout(p);
      // task-preserve appends to the merged files, so the run has a change for the coordinator to review.
      await editAgent(p, 'mock', ['task-preserve']);
      // The planner mock answers its first review of this Goal with an add_paths revision (mock_e2e.rs).
      await newGoal(p, 'Write the files; the reviewer will widen task-0');
      await plan(p);
      // task-0's check fails once (tests/support/mock_agent.rs test-repaired), so integration fails and
      // the coordinator repairs the run with a review: that review widens task-0.
      const check = JSON.stringify([fixtures.agent(context), 'test-repaired']);
      await p.run(`const field = q('start-tasks').querySelector('[data-key="test_command"]'); field.value = arg; field.dispatchEvent(new Event('input', {bubbles: true})); return true;`, check);
      await p.click('start-edit', 'Save plan edits');
      await p.until(`q('start-edit').disabled`, 'check edit saved', 30000);
      await p.click('start-run', 'Approve and run');
      await runState(context, ['waiting_approval'], 180000);
      const row = `[...document.querySelectorAll('#sessions .session-choice')].find(b => visible(b) && !b.closest('.final-step') && text(b).includes('one.txt'))`;
      await p.until(`(b => b && (b.click(), true))(${row})`, 'one.txt in the rail', 30000);
      const undo = `[...document.querySelectorAll('#activity button')].find(b => visible(b) && text(b) === acMessage('room.amendment_undo'))`;
      await p.until(`(b => b && (b.click(), true))(${undo})`, 'Undo on the applied amendment', 30000);
      await p.until(`text(q('notice')).includes(acMessage('room.amendment_undone'))`, 'amendment undone', 30000);
      // Undoing restores the earlier plan and stops the run for an explicit Resume.
      await runState(context, ['stopped']);
      for (let attempt = 0; (await context.state()).run_state === 'stopped'; attempt++) {
        if (attempt === 10) throw Error(`Resume refused: ${await p.text('notice')}`);
        await p.until(`!q('resume').disabled`, 'Resume offered', 60000);
        await p.click('resume', 'Resume');
        await new Promise(resolve => setTimeout(resolve, 3000));
      }
      await runState(context, ['waiting_approval'], 180000);
      await p.until(`visible(q('review-primary'))`, 'review shown', 60000);
      await review(p, context, {'two.txt': /implemented\n$/});
      return 'amendment applied, undone, resumed and merged';
    },
  },
];

module.exports = {steps, runState};
