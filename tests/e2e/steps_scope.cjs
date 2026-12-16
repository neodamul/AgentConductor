// GitHub #1317 S5: a task writes outside its owned paths, the run fails, the reviewer widens the
// task's scope through the scope review (preview first, then approve), resumes, and rejects the
// resulting candidate with a reason.
const helpers = () => require('./steps.cjs');

async function runState(context, wanted, ms = 60000) {
  for (let end = Date.now() + ms, state; !wanted.includes(state = (await context.state()).run_state);) {
    if (Date.now() > end) throw Error(`run state stayed ${state}, wanted ${wanted.join(' or ')}`);
    await new Promise(resolve => setTimeout(resolve, 200));
  }
}

const steps = [
  {
    name: 'goal6-scope',
    title: 'S5: an out-of-scope write fails the run; preview and approve a wider scope, resume, then reject',
    async run(context) {
      const {dismissAbout, editAgent, newGoal, plan} = helpers();
      const p = context.page;
      await dismissAbout(p);
      await editAgent(p, 'mock', ['task-stray']);
      await newGoal(p, 'Write the files and keep the plan notes');
      await plan(p);
      await p.click('start-run', 'Approve and run');
      await runState(context, ['failed'], 180000);
      // The run fails before the Room opens on its own; open it from the Tasks step.
      if (!await p.run(`return document.body.classList.contains('on-run');`)) await p.click('start-tab-tasks', 'step 4 tab');
      await p.until(`visible(q('scope-review')) && !q('scope-review').disabled`, 'scope review offered', 60000);
      await p.click('scope-review', 'Review scope');
      await p.until(`q('scope-dialog').open && text(q('scope-offending')).includes('.custom-cli/plans/')`, 'stray plan files listed');
      await p.click('scope-preview', 'Preview scope change');
      await p.until(`!q('scope-proposal').hidden && !q('scope-approve').disabled`, 'scope proposal shown');
      await p.click('scope-approve', 'Approve scope change');
      await p.until(`!q('scope-dialog').open`, 'scope change applied');
      // The applied notice asks for Resume; the other failed tasks are retried with it.
      await p.click('resume', 'Resume');
      await runState(context, ['waiting_approval'], 180000);
      await p.until(`visible(q('review-deny')) && !q('review-deny').disabled`, 'Reject offered', 60000);
      await p.click('review-deny', 'Reject candidate');
      await p.until(`q('decision-dialog').open && visible(q('dialog-reason'))`, 'reject asks for a reason');
      await p.fill('dialog-reason', 'The plan notes do not belong in the repository.');
      await p.click('dialog-confirm', 'confirm reject');
      await runState(context, ['rejected', 'stopped', 'failed', 'ready'], 60000);
      return `scope widened, resumed, rejected (${(await context.state()).run_state})`;
    },
  },
];

module.exports = {steps};
