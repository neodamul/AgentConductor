// GitHub #1317 S6: a two-Phase plan without automatic merge — Phase 1 is reviewed and merged by
// hand, the result dialog leads to the re-planned Phase 2, which is run and merged. The second step
// pauses the Phase chain first, so Phase 2 is not re-planned on its own and the result sends next_phase.
const fs = require('node:fs');
const path = require('node:path');
const helpers = () => require('./steps.cjs');

const steps = [
  {
    name: 'goal8-next-phase',
    title: 'S6: merge Phase 1 by hand, go on to the re-planned Phase 2 from the result, run and merge it',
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
      // The coordinator re-plans Phase 2 from Phase 1's results on its own; the result dialog then
      // offers it, and the operator moves on to it from there.
      await p.until(`q('result-dialog').open && q('result-dialog').dataset.nextPhase`, 'result offers the next Phase', 60000);
      await p.click('result-close', 'Plan next Phase');
      await p.until(`visible(q('start-run')) && !q('start-run').disabled && text(q('start-tasks')).includes('three.txt')`, 'Phase 2 planned and ready', 120000);
      await run(p, context);
      await review(p, context, {'three.txt': /implemented\n$/});
      return 'Phase 1 merged by hand, Phase 2 run and merged';
    },
  },
  {
    name: 'next-phase',
    title: 'S6: with the Phase chain paused, merge Phase 1 by hand and plan Phase 2 from the result dialog',
    async run(context) {
      const {dismissAbout, newGoal, plan, run, review} = helpers();
      const p = context.page;
      await dismissAbout(p);
      await newGoal(p, 'Extend the files in two Phases, planning the second by hand');
      await plan(p, ['one.txt', 'two.txt']);
      await p.run(`if (q('start-auto-merge').checked) q('start-auto-merge').click(); return true;`);
      await run(p, context);
      // D6: no UI path leaves the pause in place until Phase 1 is merged: the Room's Stop writes it,
      // but finishing the run needs Resume, which clears it (src/ui/controller/dispatch.rs), and Stop
      // planning only reaches Phase 2 once its re-plan is already recorded. So the step writes the
      // marker Stop writes, in the workspace state folder that holds the runs.
      fs.writeFileSync(path.join(context.work, 'home/.agentconductor/desktop/phase-chain.stop'), JSON.stringify({paused: true}));
      await review(p, context, {'one.txt': /implemented\n$/, 'two.txt': /implemented\n$/});
      await p.until(`q('result-dialog').open && q('result-dialog').dataset.nextPhase`, 'result offers the next Phase', 60000);
      if ((await context.state()).proposal?.slug_phase === await p.run(`return q('result-dialog').dataset.nextPhase;`)) throw Error('Phase 2 was re-planned despite the pause');
      await p.click('result-close', 'Plan next Phase');
      await p.until(`visible(q('start-run')) && !q('start-run').disabled && text(q('start-tasks')).includes('three.txt')`, 'Phase 2 planned and ready', 120000);
      await run(p, context);
      await review(p, context, {'three.txt': /implemented\n$/});
      return 'Phase chain paused; Phase 2 planned from the result dialog, run and merged';
    },
  },
];

module.exports = {steps};
