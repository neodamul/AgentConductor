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

async function addAgent(p, context, {id, args, readOnly, provider = 'custom'}) {
  await p.click('start-add', 'Add agent');
  await p.until(`q('start-agent-dialog').open`, 'agent dialog open');
  await p.choose('start-provider', provider);
  await p.fill('start-agent-id', id);
  if (provider === 'custom') {
    await p.fill('start-executable', fixtures.agent(context));
    await p.fill('start-args', JSON.stringify(args));
    // Read-only arguments let the coordinator rewrite a Goal or chat without its write permission.
    if (readOnly) { await p.run(`q('start-read-only-details').open = true; return true;`); await p.fill('start-read-only-args', JSON.stringify(readOnly)); }
  } else {
    // A known CLI: the dialog finds the executable and fills its arguments; add the model to them.
    await p.until(`q('start-executable').value.trim() !== '' && q('start-args').value.trim().startsWith('[')`, `${provider} executable found`, 30000);
    await p.run(`q('start-args').value = JSON.stringify([...JSON.parse(q('start-args').value), ...arg]); return true;`, args);
  }
  await p.click('start-agent-apply', `save agent ${id}`);
  try { await p.until(`!q('start-agent-dialog').open`, `agent ${id} saved`); }
  catch (error) { throw Error(`${error.message}; dialog says: ${await p.text('start-agent-error')}`); }
  await p.until(`document.querySelector('#start-profiles .startup-profile[data-agent=${JSON.stringify(id)}]')`, `agent card ${id}`);
}

async function plan(p, files = ['one.txt', 'two.txt', 'three.txt']) {
  if (!await p.run(`return visible(q('start-roles-next'));`)) await p.click('start-tab-team', 'step 2 tab');
  await p.click('start-roles-next', 'Save and go to step 3');
  await p.until(`visible(q('start-run')) && !q('start-run').disabled`, 'plan ready to run', 120000);
  const tasks = await p.text('start-tasks');
  for (const file of files) if (!tasks.includes(file)) throw Error(`plan lacks ${file}: ${tasks}`);
}

async function run(p, context) {
  if (!await p.run(`return visible(q('start-run'));`)) await p.click('start-tab-review', 'step 3 tab');
  const before = context && (await context.state()).run_state;
  await p.click('start-run', 'Approve and run');
  // A Goal that already has a finished run keeps its Review tab enabled; wait for the new run first.
  for (let end = Date.now() + 60000; context && (await context.state()).run_state === before;) {
    if (Date.now() > end) throw Error(`the run did not start (still ${before})`);
    await new Promise(resolve => setTimeout(resolve, 200));
  }
  await p.until(`q('start-tab-merge') && !q('start-tab-merge').disabled`, 'run reached review and merge', 180000);
  // S4: the task rail ends with every task done.
  await p.click('rail-tab-tasks', 'Phase·Task rail tab');
  await p.until(`/\\b(\\d+)\\/\\1\\b/.test(text(q('rail-done')))`, 'rail shows every task done');
}

// The footer walks approve -> merge -> result; each decision asks for confirmation first.
async function review(p, context, expect) {
  if (!await p.run(`return visible(q('review-primary'));`)) await p.click('start-tab-merge', 'step 6 tab');
  for (const mode of ['approve', 'merge']) {
    // "Open the full change" first when the footer asks for it, as a reviewer does.
    if (mode === 'approve') {
      await p.until(`['open', 'approve'].includes(q('review-primary').dataset.mode) && !q('review-primary').disabled`, 'review offered', 60000);
      if (await p.run(`return q('review-primary').dataset.mode === 'open';`)) await p.click('review-primary', 'Open the full change');
    }
    await p.until(`q('review-primary').dataset.mode === ${JSON.stringify(mode)} && !q('review-primary').disabled`, `${mode} offered`, 60000);
    await p.click('review-primary', mode);
    try { await p.until(`q('decision-dialog').open`, `${mode} confirmation`, 10000); }
    catch (error) { throw Error(`${error.message}; Review latest shown: ${await p.run(`return visible(q('review-latest'));`)}`); }
    await p.click('dialog-confirm', `confirm ${mode}`);
  }
  await p.until(`q('review-primary').dataset.mode === 'result'`, 'run finished', 60000);
  const state = await context.state();
  if (state.run_state !== 'completed') throw Error(`backend run state is ${state.run_state}`);
  const show = file => execFileSync('git', ['-C', path.join(context.work, 'repo'), 'show', `main:${file}`], {encoding: 'utf8'});
  const wanted = typeof expect === 'string' ? {'one.txt': expect, 'two.txt': expect, 'three.txt': expect} : expect;
  for (const [file, content] of Object.entries(wanted)) if (content instanceof RegExp ? !content.test(show(file)) : show(file) !== content) throw Error(`main:${file} is ${JSON.stringify(show(file))}, expected ${JSON.stringify(content)}`);
}

// Small on purpose: the live lane spends as little of the model as a real Goal can.
const LIVE_GOAL = 'Create a file named one.txt in the repository root whose only line is: hello. Use one task. Do not change any other file.';

// S3 of the plan: change an agent's arguments through its card's Edit button.
async function editAgent(p, id, args, readOnly) {
  await p.click('rail-tab-agents', 'Agents rail tab');
  const card = `[...document.querySelectorAll('.startup-profile[data-agent=${JSON.stringify(id)}]')].find(visible)`;
  await p.until(card, `${id} card visible`);
  await p.run(`[...${card}.querySelectorAll('button')].find(b => b.textContent.includes(acMessage('startup.edit'))).click(); return true;`);
  await p.until(`q('start-agent-dialog').open && q('start-agent-id').value === ${JSON.stringify(id)}`, `edit dialog for ${id}`);
  await p.fill('start-args', JSON.stringify(args));
  // Read-only arguments let the coordinator rewrite a Goal or chat without its write permission.
  if (readOnly) { await p.run(`q('start-read-only-details').open = true; return true;`); await p.fill('start-read-only-args', JSON.stringify(readOnly)); }
  await p.click('start-agent-apply', `save ${id}`);
  await p.until(`!q('start-agent-dialog').open`, `${id} saved`);
}

async function newGoal(p, goal) {
  if (!await p.run(`return visible(q('start-new-goal'));`)) await p.click('start-tab-workspace', 'step 1 tab');
  const before = await p.text('start-current-goal');
  await p.click('start-new-goal', 'New Goal');
  await p.until(`text(q('start-current-goal')) !== ${JSON.stringify(before)} && !q('start-goal').disabled && !q('start-goal').value`, 'empty Goal field for the new Goal');
  await p.fill('start-goal', goal);
  await p.click('start-save', 'Save and go to step 2');
}

const steps = [
  {
    name: 'agents',
    title: 'S1: register the coordinator and worker agents through the agent dialog',
    async run(context) {
      const p = context.page;
      await dismissAbout(p);
      // P3 live lane (D2): one OpenCode agent on a free model is both coordinator and worker.
      if (context.live) {
        await addAgent(p, context, {id: 'oc', provider: 'opencode', args: ['--model', context.live]});
        return `OpenCode on ${context.live}`;
      }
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
      await p.choose('start-coordinator', context.live ? 'oc' : 'planner');
      await p.fill('start-goal', context.live ? LIVE_GOAL : 'Create one.txt, two.txt and three.txt');
      await p.click('start-save', 'Save and go to step 2');
      await p.until(`q('start-tab-team').getAttribute('aria-selected') === 'true' || q('start-panel-team').classList.contains('active') || visible(q('start-panel-team'))`, 'step 2 (agent roles) shown');
      return 'workspace saved';
    },
  },
  {
    name: 'goal1-plan',
    title: 'S1: keep the role defaults and let the coordinator draft the plan',
    async run(context) { await dismissAbout(context.page); await plan(context.page, context.live ? ['one.txt'] : undefined); return 'plan ready'; },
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
      await review(context.page, context, context.live ? {'one.txt': /hello/} : 'implemented\n');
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
      await editAgent(p, 'mock', ['task-preserve']);
      await newGoal(p, 'Extend one.txt, two.txt and three.txt');
      await plan(p);
      await run(p);
      await review(p, context, 'implemented\nimplemented\n');
      const goals = await p.text('start-goal-count');
      if (!goals.includes('2')) throw Error(`Goal list count is ${goals}`);
      return 'second Goal merged';
    },
  },
];

steps.push(...require('./steps_goals.cjs').steps, ...require('./steps_extras.cjs').steps, ...require('./steps_workspaces.cjs').steps, ...require('./steps_menu.cjs').steps, ...require('./steps_controls.cjs').steps, ...require('./steps_scope.cjs').steps, ...require('./steps_planning.cjs').steps, ...require('./steps_phase.cjs').steps, ...require('./steps_chat.cjs').steps, ...require('./steps_room.cjs').steps, ...require('./steps_sessions.cjs').steps, ...require('./steps_update.cjs').steps, ...require('./steps_mcp.cjs').steps, ...require('./steps_workspaces.cjs').late, ...require('./steps_restart.cjs').steps, ...require('./steps_failures.cjs').steps, ...require('./steps_models.cjs').steps, ...require('./steps_tools.cjs').steps, ...require('./steps_folder.cjs').steps);
Object.assign(module.exports, {dismissAbout, addAgent, editAgent, newGoal, plan, run, review});

module.exports.steps = steps;
