// GitHub #1312: the normal release walkthrough, in order. Each step starts from the previous step's
// checkpoint, so a run can resume at any of them (D4). Steps act only through the page.
const fs = require('node:fs');
const path = require('node:path');
const fixtures = require('./fixtures.cjs');
const {execFileSync} = require('node:child_process');

// The first launch shows the About screen once, and a blank workspace asks for a name; the walkthrough
// names the opened workspace in its own form instead.
async function dismissAbout(p) {
  await new Promise(resolve => setTimeout(resolve, 500));
  if (await p.run(`return visible(q('about-start'));`)) await p.click('about-start', 'About: Get started');
  if (await p.run(`return q('start-new-workspace').open;`)) await p.click('start-new-cancel', 'New workspace: Cancel');
  await p.until(`!q('start-new-workspace').open && !q('about-dialog').open`, 'start dialogs closed');
}

async function addAgent(p, context, {id, args}) {
  await p.click('start-add', 'Add agent');
  await p.until(`q('start-agent-dialog').open`, 'agent dialog open');
  await p.choose('start-provider', 'custom');
  await p.fill('start-agent-id', id);
  await p.fill('start-executable', fixtures.agent(context));
  await p.fill('start-args', JSON.stringify(args));
  // A new profile defaults its fallback to an existing agent; the fixtures share one quota group.
  await p.choose('start-fallback-agent', '');
  await p.click('start-agent-apply', `save agent ${id}`);
  try { await p.until(`!q('start-agent-dialog').open`, `agent ${id} saved`); }
  catch (error) { throw Error(`${error.message}; dialog says: ${await p.text('start-agent-error')}`); }
  await p.until(`[...document.querySelectorAll('#start-profiles .startup-profile')].some(c => c.textContent.includes(${JSON.stringify(id)}))`, `agent card ${id}`);
}

async function plan(p) {
  if (!await p.run(`return visible(q('start-roles-next'));`)) await p.click('start-tab-team', 'step 2 tab');
  await p.click('start-roles-next', 'Save and go to step 3');
  await p.until(`visible(q('start-run')) && !q('start-run').disabled`, 'plan ready to run', 120000);
  const tasks = await p.text('start-tasks');
  for (const file of ['one.txt', 'two.txt', 'three.txt']) if (!tasks.includes(file)) throw Error(`plan lacks ${file}: ${tasks}`);
}

async function run(p) {
  if (!await p.run(`return visible(q('start-run'));`)) await p.click('start-tab-review', 'step 3 tab');
  await p.click('start-run', 'Approve and run');
  await p.until(`q('start-tab-merge') && !q('start-tab-merge').disabled`, 'run reached review and merge', 180000);
  // S4: the task rail ends with every task done.
  await p.click('rail-tab-tasks', 'Phase·Task rail tab');
  await p.until(`document.body.innerText.includes('3/3')`, 'rail shows 3/3 tasks done');
}

// The footer walks approve -> merge -> result; each decision asks for confirmation first.
async function review(p, context, expect) {
  if (!await p.run(`return visible(q('review-primary'));`)) await p.click('start-tab-merge', 'step 6 tab');
  for (const mode of ['approve', 'merge']) {
    await p.until(`q('review-primary').dataset.mode === ${JSON.stringify(mode)} && !q('review-primary').disabled`, `${mode} offered`, 60000);
    await p.click('review-primary', mode);
    await p.until(`q('decision-dialog').open`, `${mode} confirmation`);
    await p.click('dialog-confirm', `confirm ${mode}`);
  }
  await p.until(`q('review-primary').dataset.mode === 'result'`, 'run finished', 60000);
  const state = await context.state();
  if (state.run_state !== 'completed') throw Error(`backend run state is ${state.run_state}`);
  const show = file => execFileSync('git', ['-C', path.join(context.work, 'repo'), 'show', `main:${file}`], {encoding: 'utf8'});
  for (const file of ['one.txt', 'two.txt', 'three.txt']) if (show(file) !== expect) throw Error(`main:${file} is ${JSON.stringify(show(file))}, expected ${JSON.stringify(expect)}`);
}

const steps = [
  {
    name: 'agents',
    title: 'S1: register the coordinator and worker agents through the agent dialog',
    async run(context) {
      const p = context.page;
      await dismissAbout(p);
      await addAgent(p, context, {id: 'planner', args: ['plan']});
      await addAgent(p, context, {id: 'mock', args: ['task']});
      return '2 fixture agents';
    },
  },
  {
    name: 'workspace',
    title: 'S1: name the workspace, pick the repository and coordinator, write the first Goal',
    async run(context) {
      const p = context.page;
      await dismissAbout(p);
      await p.fill('start-name', 'E2E walkthrough');
      await p.click('start-browse', 'Browse repository');
      await p.until(`q('start-repository').value.endsWith('repo')`, 'repository filled from the picker');
      await p.choose('start-coordinator', 'planner');
      await p.fill('start-goal', 'Create one.txt, two.txt and three.txt');
      await p.click('start-save', 'Save and go to step 2');
      await p.until(`q('start-tab-team').getAttribute('aria-selected') === 'true' || q('start-panel-team').classList.contains('active') || visible(q('start-panel-team'))`, 'step 2 (agent roles) shown');
      return 'workspace saved';
    },
  },
  {
    name: 'goal1-plan',
    title: 'S1: keep the role defaults and let the coordinator draft the plan',
    async run(context) { await dismissAbout(context.page); await plan(context.page); return 'plan with 3 tasks'; },
  },
  {
    name: 'goal1-run',
    title: 'S1: approve the plan and run the three tasks to review',
    async run(context) { await dismissAbout(context.page); await run(context.page); return 'run waiting for review'; },
  },
  {
    name: 'goal1-review',
    title: 'S1/S5: approve the verified change, merge it, and see the finished result',
    async run(context) {
      await dismissAbout(context.page);
      await review(context.page, context, 'implemented\n');
      return 'merged into main';
    },
  },
  {
    name: 'goal2',
    title: 'S1/S3: edit the worker agent, add a second Goal, and run it through to merge',
    async run(context) {
      const p = context.page;
      await dismissAbout(p);
      // S3: change the worker through its card's Edit button; it now extends the files instead of replacing them.
      await p.click('rail-tab-agents', 'Agents rail tab');
      await p.until(`[...document.querySelectorAll('.startup-profile[data-agent="mock"]')].some(visible)`, 'mock card visible');
      await p.run(`const card = [...document.querySelectorAll('.startup-profile[data-agent="mock"]')].find(visible);
        [...card.querySelectorAll('button')].find(b => b.textContent.includes(acMessage('startup.edit'))).click(); return true;`);
      await p.until(`q('start-agent-dialog').open && q('start-agent-id').value === 'mock'`, 'edit dialog for mock');
      await p.fill('start-args', JSON.stringify(['task-preserve']));
      await p.click('start-agent-apply', 'save mock');
      await p.until(`!q('start-agent-dialog').open`, 'mock saved');
      if (!await p.run(`return visible(q('start-new-goal'));`)) await p.click('start-tab-workspace', 'step 1 tab');
      await p.click('start-new-goal', 'New Goal');
      await p.until(`text(q('start-page-title')) !== ${JSON.stringify('Create one.txt, two.txt and three.txt')} && !q('start-goal').disabled && !q('start-goal').value`, 'empty Goal field for the new Goal');
      await p.fill('start-goal', 'Extend one.txt, two.txt and three.txt');
      await p.click('start-save', 'Save and go to step 2');
      await plan(p);
      await run(p);
      await review(p, context, 'implemented\nimplemented\n');
      const goals = await p.text('start-goal-count');
      if (!goals.includes('2')) throw Error(`Goal list count is ${goals}`);
      return 'second Goal merged';
    },
  },
];

steps.push(...require('./steps_extras.cjs').steps);

module.exports = {steps};
