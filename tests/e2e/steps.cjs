// GitHub #1312: the normal release walkthrough, in order. Each step starts from the previous step's
// checkpoint, so a run can resume at any of them (D4). Steps act only through the page.
const fs = require('node:fs');
const path = require('node:path');
const fixtures = require('./fixtures.cjs');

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
    async run(context) {
      const p = context.page;
      await dismissAbout(p);
      await p.click('start-roles-next', 'Save and go to step 3');
      await p.until(`visible(q('start-run')) && !q('start-run').disabled`, 'plan ready to run', 120000);
      const tasks = await p.text('start-tasks');
      for (const file of ['one.txt', 'two.txt', 'three.txt']) if (!tasks.includes(file)) throw Error(`plan lacks ${file}: ${tasks}`);
      return 'plan with 3 tasks';
    },
  },
];

module.exports = {steps};
