// GitHub #1317 S6: a two-Phase plan without automatic merge — Phase 1 is reviewed and merged by
// hand, then the operator plans Phase 2 from the Goal's plan (next_phase), runs it and merges it.
const helpers = () => require('./steps.cjs');

const steps = [
  {
    name: 'goal8-next-phase',
    title: 'S6: merge Phase 1 by hand, then plan Phase 2 from the Goal\'s plan, run and merge it',
    async run(context) {
      const {dismissAbout, editAgent, plan, run, review} = helpers();
      const p = context.page;
      await dismissAbout(p);
      await editAgent(p, 'planner', ['plan-phases'], ['plan-phases', '--read-only']);
      // The S3 Goal is planned but not run; replace its objective and plan it in two Phases.
      if (!await p.run(`return visible(q('start-goal'));`)) await p.click('start-tab-workspace', 'step 1 tab');
      await p.fill('start-goal', 'Extend the files in two Phases by hand');
      await p.click('start-save', 'Save and go to step 2');
      await plan(p, ['one.txt', 'two.txt']);
      await p.run(`if (q('start-auto-merge').checked) q('start-auto-merge').click(); return true;`);
      await run(p, context);
      await review(p, context, {'one.txt': /implemented\n$/, 'two.txt': /implemented\n$/});
      // Back on the plan, the next Phase waits for the operator to plan it.
      const phase2 = `[...document.querySelectorAll('#start-panel-review button, #start-plan-phases button')].find(b => visible(b) && !b.disabled && text(b) === acMessage('startup.plan_phase', {value1: 2}))`;
      await p.click('start-tab-review', 'step 3 tab');
      await p.until(phase2, 'Plan phase 2 offered', 60000);
      await p.run(`${phase2}.click(); return true;`);
      await p.until(`visible(q('start-run')) && !q('start-run').disabled && text(q('start-tasks')).includes('three.txt')`, 'Phase 2 planned and ready', 120000);
      await run(p, context);
      await review(p, context, {'three.txt': /implemented\n$/});
      return 'Phase 1 merged by hand, Phase 2 planned, run and merged';
    },
  },
];

module.exports = {steps};
