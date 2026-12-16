// GitHub #1317 S6: a two-Phase plan without automatic merge — Phase 1 is reviewed and merged by
// hand, the result dialog leads to the re-planned Phase 2, which is run and merged. (next_phase is
// sent only when Phase 2 was not re-planned automatically, so it stays planned in coverage.json.)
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
];

module.exports = {steps};
