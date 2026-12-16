// GitHub #1317 S3: planning controls on step 1-3 — let the coordinator rewrite the Goal, read an
// existing Markdown plan, edit a task and save the edit, then replace the plan with a manual one.
const fs = require('node:fs');
const path = require('node:path');
const helpers = () => require('./steps.cjs');

const steps = [
  {
    name: 'goal7-planning',
    title: 'S3: optimize the Goal, read a Markdown plan, save a task edit, then write the plan manually',
    before(context) {
      fs.writeFileSync(path.join(context.work, 'plan.md'), '# Plan\n\n1. Write one.txt\n2. Write two.txt\n3. Write three.txt\n');
    },
    async run(context) {
      const {dismissAbout, editAgent} = helpers();
      const p = context.page;
      await dismissAbout(p);
      await editAgent(p, 'mock', ['task']);
      await editAgent(p, 'planner', ['plan'], ['plan']);
      // The rejected Goal from S5 is still open (in progress); give it a rough objective to optimize.
      if (!await p.run(`return visible(q('start-optimize-button'));`)) await p.click('start-tab-workspace', 'step 1 tab');
      await p.fill('start-goal', 'make some files');
      await p.click('start-optimize-button', 'Optimize goal');
      try { await p.until(`q('start-optimize').open && visible(q('start-optimize-use'))`, 'optimized goal proposed', 60000); } catch (error) { throw Error(`${error.message}: ${await p.run(`return q('start-optimize-status').title + ' | ' + text(q('start-notice'));`)}`); }
      await p.click('start-optimize-use', 'Use the optimized goal');
      await p.until(`q('start-goal').value.startsWith('Create one.txt, two.txt and three.txt, each')`, 'Goal replaced');
      await p.click('start-save', 'Save and go to step 2');
      await p.click('start-tab-review', 'step 3 tab');
      await p.click('start-read-plan', 'Read plan');
      await p.until(`visible(q('start-run')) && !q('start-run').disabled && text(q('start-tasks')).includes('three.txt')`, 'plan read into tasks', 120000);
      // Edit the first task's direction like a reviewer and save it.
      await p.run(`const field = q('start-tasks').querySelector('[data-key="prompt"]'); field.value = 'one.txt with a greeting'; field.dispatchEvent(new Event('input', {bubbles: true})); return true;`);
      await p.click('start-edit', 'Save plan edits');
      await p.until(`q('start-edit').disabled && q('start-tasks').querySelector('[data-key="prompt"]').value === 'one.txt with a greeting'`, 'task edit saved');
      await p.click('start-draft', 'Write plan manually');
      await p.until(`text(q('start-notice')).length && !text(q('start-tasks')).includes('three.txt')`, 'manual plan replaced the read plan', 30000);
      return 'optimized, read, edited, drafted';
    },
  },
];

module.exports = {steps};
