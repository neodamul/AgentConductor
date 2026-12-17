// GitHub #1317 S3: planning controls on steps 1-3 — let the coordinator rewrite the Goal, plan it,
// then edit a task's direction and save the edit. Read plan and Write plan manually have no visible
// control (plan_review.css follows the mock), so read_plan and draft are exempt in coverage.json.
const fs = require('node:fs');
const path = require('node:path');
const helpers = () => require('./steps.cjs');

const steps = [
  {
    name: 'goal7-planning',
    title: 'S3: optimize the Goal, clear the baseline (ignore an OS file, commit the rest), plan, then save a task edit',
    async run(context) {
      const {dismissAbout, editAgent} = helpers();
      const p = context.page;
      await dismissAbout(p);
      await editAgent(p, 'mock', ['task']);
      await editAgent(p, 'planner', ['plan'], ['plan', '--read-only']);
      // The rejected Goal from S5 is still open (in progress); give it a rough objective to optimize.
      if (!await p.run(`return visible(q('start-optimize-button'));`)) await p.click('start-tab-workspace', 'step 1 tab');
      await p.fill('start-goal', 'make some files');
      await p.click('start-optimize-button', 'Optimize goal');
      try { await p.until(`q('start-optimize').open && visible(q('start-optimize-use'))`, 'optimized goal proposed', 60000); } catch (error) { throw Error(`${error.message}: ${await p.run(`return q('start-optimize-status').title + ' | ' + text(q('start-notice'));`)}`); }
      await p.click('start-optimize-use', 'Use the optimized goal');
      await p.until(`q('start-goal').value.startsWith('Create one.txt, two.txt and three.txt, each')`, 'Goal replaced');
      await p.click('start-save', 'Save and go to step 2');
      // The S5 reject left its stray plan notes in the repository (#1326), and a Finder file joins
      // them: the clean-baseline dialog first offers to ignore the OS file, then to commit the rest.
      fs.writeFileSync(path.join(context.work, 'repo', '.DS_Store'), 'finder');
      await p.until(`visible(q('start-roles-next'))`, 'step 2 shown');
      await p.click('start-roles-next', 'Save and go to step 3');
      await p.until(`q('start-baseline').open && visible(q('start-baseline-ignore'))`, 'baseline dialog offers to ignore the OS file', 60000);
      await p.click('start-baseline-ignore', 'Ignore OS files');
      // Stray notes the task CLI left are moved out of the project (src/workflow/stray.rs); when none
      // remain the dialog closes after the ignore, otherwise it lists them to commit.
      const left = await p.until(`!q('start-baseline').open ? 'clean' : !visible(q('start-baseline-ignore')) && text(q('start-baseline-files')).includes('.custom-cli/') && 'listed'`, 'baseline dialog closes or lists the remaining changes', 30000);
      if (left === 'listed') await p.click('start-baseline-commit', 'Commit and continue');
      await p.until(`visible(q('start-run')) && !q('start-run').disabled`, 'plan ready to run', 120000);
      // Edit the first task's direction like a reviewer and save it.
      await p.run(`const field = q('start-tasks').querySelector('[data-key="prompt"]'); field.value = 'one.txt with a greeting'; field.dispatchEvent(new Event('input', {bubbles: true})); return true;`);
      await p.click('start-edit', 'Save plan edits');
      await p.until(`q('start-edit').disabled && q('start-tasks').querySelector('[data-key="prompt"]').value === 'one.txt with a greeting'`, 'task edit saved', 30000);
      return 'optimized, planned, edited';
    },
  },
];

module.exports = {steps};
