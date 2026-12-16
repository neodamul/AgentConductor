// GitHub #1317 S1b/S2: more than one workspace, and the Goal list of a workspace with finished Goals.
const helpers = () => require('./steps.cjs');

// Opens the app menu's Workspace group, where the workspace rows and actions live.
async function workspaceGroup(p) {
  // A closed menu keeps its last rows until it re-renders; drop them so only the fresh rows are clicked.
  if (await p.run(`const l = q('start-workspace-list'); if (l.hidden) l.replaceChildren(); return l.hidden;`)) await p.click('start-app-menu', 'app menu');
  const parent = `[...document.querySelectorAll('#start-workspace-list .menu-parent')].find(b => b.textContent.trim().startsWith(acMessage('startup.menu_workspace')))`;
  await p.until(parent, 'Workspace menu group');
  await p.run(`const b = ${parent}; if (b.getAttribute('aria-expanded') !== 'true') b.click(); return true;`);
}

// Clicks the visible Workspace-group entry whose text includes the given words.
async function menu(p, words) {
  await workspaceGroup(p);
  const entry = `[...document.querySelectorAll('#start-workspace-list button')].find(b => visible(b) && b.textContent.includes(${JSON.stringify(words)}))`;
  await p.until(`(b => b && (b.click(), true))(${entry})`, `menu entry ${words}`);
}

// The workspace row of the app menu; `button` picks the row's own action (switch, hide, delete).
async function row(p, name, button) {
  await workspaceGroup(p);
  const found = `[...document.querySelectorAll('#start-workspace-list .workspace-row')].find(r => r.firstElementChild.textContent.replace('✓ ', '') === ${JSON.stringify(name)})`;
  // Found and clicked in one go: the menu re-renders its rows while it loads.
  const click = `(r => r && ((${JSON.stringify(button || '')} ? r.querySelector(${JSON.stringify(button || '')}) : r.firstElementChild).click(), true))(${found})`;
  try { await p.until(click, `workspace row ${name}`); }
  catch (error) { throw Error(`${error.message}; menu: ${await p.run(`return text(q('start-workspace-list'));`)}`); }
}

const named = (p, name) => p.until(`text(q('start-workspace-name')) === ${JSON.stringify(name)}`, `workspace ${name} open`, 30000);

const MAIN = 'E2E walkthrough', SECOND = 'E2E second', THROWAWAY = 'E2E throwaway';

async function goalList(p) {
  await p.click('start-goal-list-open', 'Goal list');
  await p.until(`q('start-goals').open && document.querySelectorAll('#start-goal-list [data-slug]').length > 0`, 'Goal list open with rows');
}
const goalRow = index => `document.querySelectorAll('#start-goal-list [data-slug]')[${index}]`;

const steps = [
  {
    name: 'workspaces',
    title: 'S1b: create a second workspace, switch, hide it from the menu, reopen it from the saved list, delete it',
    async run(context) {
      const p = context.page;
      await helpers().dismissAbout(p);
      await named(p, MAIN);
      await menu(p, 'New workspace');
      await p.until(`q('start-new-workspace').open`, 'New workspace dialog');
      await p.fill('start-new-name', SECOND);
      await p.click('start-new-create', 'Create workspace');
      await named(p, SECOND);
      await row(p, MAIN);
      await named(p, MAIN);
      await p.until(`text(q('start-goal-count')).includes('4')`, 'the first workspace keeps its 4 Goals');
      await row(p, SECOND, '.workspace-remove');
      await p.until(`![...document.querySelectorAll('#start-workspace-list .workspace-row')].some(r => r.textContent.includes(${JSON.stringify(SECOND)}))`, 'second workspace hidden from the menu');
      await menu(p, 'Open existing workspace');
      const saved = `[...document.querySelectorAll('#start-saved-list button')].find(b => b.textContent.includes(${JSON.stringify(SECOND)}))`;
      await p.until(`q('start-open-workspace').open && ${saved}`, 'saved list offers the hidden workspace');
      await p.run(`${saved}.click(); return true;`);
      await named(p, SECOND);
      await row(p, MAIN);
      await named(p, MAIN);
      await row(p, SECOND, '.workspace-remove:last-child');
      await p.until(`q('start-delete-workspace').open`, 'delete confirmation');
      await p.click('start-delete-confirm', 'Delete workspace');
      await p.until(`text(q('start-notice')).startsWith(acMessage('startup.workspace_deleted_recovery_data', {value1: ''}))`, 'workspace deleted notice', 30000);
      await menu(p, 'Open existing workspace');
      await p.until(`q('start-open-workspace').open`, 'saved list');
      const left = await p.run(`return text(q('start-saved-list'));`);
      if (left.includes(SECOND)) throw Error(`deleted workspace still saved: ${left}`);
      await p.run(`q('start-open-workspace').close(); return true;`);
      return 'created, switched, hidden, reopened, deleted';
    },
  },
  {
    name: 'goal-list',
    title: 'S2: from the Goal list read token usage, delete the newest Goal and open the first one read-only',
    async run(context) {
      const p = context.page;
      await helpers().dismissAbout(p);
      await goalList(p);
      const count = await p.run(`return document.querySelectorAll('#start-goal-list [data-slug]').length;`);
      await p.run(`${goalRow(count - 1)}.querySelector('.goal-tokens').click(); return true;`);
      await p.until(`q('start-token-usage').open`, 'token usage dialog');
      await p.run(`q('start-token-usage').close(); return true;`);
      // The newest Goal is the open one; delete it, then open the first Goal from the list.
      await p.run(`${goalRow(0)}.querySelector('.goal-trash').click(); return true;`);
      await p.until(`q('start-delete-goal').open && !q('start-delete-goal-confirm').disabled`, 'delete Goal confirmation');
      await p.click('start-delete-goal-confirm', 'Delete Goal');
      await p.until(`!q('start-delete-goal').open`, 'Goal deleted', 30000);
      await p.until(`document.querySelectorAll('#start-goal-list [data-slug]').length === ${count - 1}`, `${count - 1} Goals listed`);
      await p.run(`${goalRow(count - 2)}.querySelector('.goal-select').click(); return true;`);
      await p.until(`q('start-goal').readOnly && q('start-goal').value === 'Create one.txt, two.txt and three.txt'`, 'the first Goal opens read-only', 30000);
      return `usage read, Goal opened read-only, ${count - 1} Goals left`;
    },
  },
];

// Runs last: it adds a third workspace, and the steps before it count the workspaces.
const late = [
  {
    name: 'stop-planning',
    title: 'S3: deleting a workspace while it plans stops the planner first; the first workspace is untouched',
    async run(context) {
      const {dismissAbout, editAgent} = helpers();
      const p = context.page;
      await dismissAbout(p);
      // Agents are shared by workspaces. plan-slow answers after 30 s, long enough to delete mid-plan.
      await editAgent(p, 'planner', ['plan-slow'], ['plan-slow', '--read-only']);
      await menu(p, 'New workspace');
      await p.until(`q('start-new-workspace').open`, 'New workspace dialog');
      await p.fill('start-new-name', THROWAWAY);
      await p.click('start-new-create', 'Create workspace');
      await named(p, THROWAWAY);
      // A project belongs to one workspace, so this one gets its own repository, typed in.
      const repo = require('./fixtures.cjs').repository(require('node:path').join(context.work, 'throwaway'));
      await p.fill('start-repository', repo);
      // A new workspace opens on an empty Goal draft.
      await p.fill('start-goal', 'Plan slowly, then be deleted');
      await p.click('start-save', 'Save and go to step 2');
      try { await p.until(`visible(q('start-roles-next'))`, 'step 2 shown'); } catch (error) { throw Error(`${error.message}: ${await p.text('start-notice')}`); }
      await p.click('start-roles-next', 'Save and go to step 3');
      for (let end = Date.now() + 20000; (await context.state()).job?.kind !== 'plan';) {
        if (Date.now() > end) throw Error('planning did not start');
        await new Promise(resolve => setTimeout(resolve, 200));
      }
      await row(p, THROWAWAY, '.workspace-remove:last-child');
      await p.until(`q('start-delete-workspace').open`, 'delete confirmation');
      await p.click('start-delete-confirm', 'Delete workspace');
      await p.until(`text(q('start-notice')).startsWith(acMessage('startup.workspace_deleted_recovery_data', {value1: ''}))`, 'workspace deleted after planning stopped', 60000);
      await row(p, MAIN);
      await named(p, MAIN);
      // The planner stays plan-slow: every step sets the planner it needs (the first workspace
      // reopens on its stopped run, where agents cannot be edited).
      return 'planning stopped, workspace deleted, back in the first workspace';
    },
  },
];

module.exports = {steps, late};
