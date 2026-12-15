// GitHub #1312 S5/S6: more Goals on the same workspace — a two-Phase plan with automatic merge, and a
// review that asks for changes before it approves.
const helpers = () => require('./steps.cjs');

const steps = [
  {
    name: 'goal3-phases',
    title: 'S6/S3: a two-Phase plan; automatic merge carries Phase 1 into Phase 2, which is merged by hand',
    async run(context) {
      const {dismissAbout, editAgent, newGoal, plan, run, review} = helpers();
      const p = context.page;
      await dismissAbout(p);
      await editAgent(p, 'planner', ['plan-phases']);
      await newGoal(p, 'Extend the files in two Phases');
      await plan(p, ['one.txt', 'two.txt']);
      await p.until(`visible(q('start-auto-merge'))`, 'automatic merge offered for a multi-Phase plan');
      await p.run(`if (!q('start-auto-merge').checked) q('start-auto-merge').click(); return true;`);
      await p.until(`q('start-auto-merge').checked`, 'automatic merge on');
      await p.click('start-run', 'Approve and run Phase 1');
      // Phase 1 merges on its own and Phase 2 is re-planned from its results; it waits for its own start.
      await p.until(`visible(q('start-run')) && !q('start-run').disabled && text(q('start-tasks')).includes('three.txt')`, 'Phase 2 re-planned and ready', 180000);
      const merged = require('node:child_process').execFileSync('git', ['-C', require('node:path').join(context.work, 'repo'), 'show', 'main:one.txt'], {encoding: 'utf8'});
      if (merged !== 'implemented\n'.repeat(3)) throw Error(`Phase 1 was not merged automatically: one.txt is ${JSON.stringify(merged)}`);
      await p.run(`if (q('start-auto-merge').checked) q('start-auto-merge').click(); return true;`);
      await run(p);
      await review(p, context, {'one.txt': 'implemented\n'.repeat(3), 'two.txt': 'implemented\n'.repeat(3), 'three.txt': 'implemented\n'.repeat(3)});
      return 'two Phases merged';
    },
  },
  {
    name: 'goal4-revise',
    title: 'S5: the review asks for changes to one task, the task runs again, then the change is approved and merged',
    async run(context) {
      const {dismissAbout, editAgent, newGoal, plan, run, review} = helpers();
      const p = context.page;
      await dismissAbout(p);
      await editAgent(p, 'planner', ['plan']);
      await newGoal(p, 'Extend the files once more');
      await plan(p);
      await run(p);
      // Direction for one task goes from that task's view: pick T1 in the rail, then send feedback.
      const t1 = `[...document.querySelectorAll('#sessions .session-choice')].find(b => visible(b) && !b.closest('.final-step') && text(b).includes('one.txt'))`;
      await p.until(t1, 'task one.txt in the rail');
      await p.run(`${t1}.click(); return true;`);
      await p.until(`visible(q('feedback')) && text(q('selected-agent')).includes('one.txt')`, 'feedback addressed to one.txt');
      await p.fill('feedback', 'Add one more line to this file.');
      await p.click('send-feedback', 'Send feedback');
      await p.until(`text(q('send-feedback')) !== '' && !q('send-feedback').disabled`, 'feedback sent');
      for (let end = Date.now() + 180000, state; (state = (await context.state()).run_state) !== 'waiting_approval';) {
        if (Date.now() > end) throw Error(`revised run did not return to review: ${state}`);
        await new Promise(resolve => setTimeout(resolve, 300));
      }
      // The finished revision brings the screen back to the review on its own.
      await p.until(`visible(q('review-primary'))`, 'review shown again', 60000);
      await review(p, context, {'one.txt': 'implemented\n'.repeat(5), 'two.txt': 'implemented\n'.repeat(4), 'three.txt': 'implemented\n'.repeat(4)});
      return 'revised once, then merged';
    },
  },
];

module.exports = {steps};
