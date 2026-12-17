// GitHub #1317 S2: Goal sources over MCP — in a throwaway workspace, register the offline MCP server
// (tests/support/mcp_server.py) by importing settings JSON, rediscover its tools, add a Jira
// reference to the Goal, preview what the coordinator reads and summarizes, and apply it.
const fs = require('node:fs');
const path = require('node:path');
const fixtures = require('./fixtures.cjs');
const helpers = () => require('./steps.cjs');
const {menu, named, row, THROWAWAY} = require('./steps_workspaces.cjs');

const steps = [
  {
    name: 'mcp-sources',
    title: 'S2: import an MCP server, rediscover it, reference a Jira issue, preview and apply the source',
    async run(context) {
      const {dismissAbout, editAgent} = helpers();
      const p = context.page;
      await dismissAbout(p);
      // Agents are shared by workspaces. plan-slow answers source prompts at once and plans after
      // 30 s, which the next step uses to delete this workspace mid-plan.
      await editAgent(p, 'planner', ['plan-slow'], ['plan-slow', '--read-only']);
      await menu(p, 'New workspace');
      await p.until(`q('start-new-workspace').open`, 'New workspace dialog');
      await p.fill('start-new-name', THROWAWAY);
      await p.click('start-new-create', 'Create workspace');
      await named(p, THROWAWAY);
      // A project belongs to one workspace, so this one gets its own repository, typed in.
      await p.fill('start-repository', fixtures.repository(path.join(context.work, 'throwaway')));
      // A new workspace opens on an empty Goal draft.
      await p.fill('start-goal', 'Rotate the refresh tokens');
      await p.click('start-save', 'Save');
      await p.until(`text(q('start-notice')) === '' || !q('start-notice').classList.contains('error')`, 'saved');
      await p.click('start-settings-button', 'Settings');
      await p.until(`q('start-settings').open && visible(q('start-mcp-settings'))`, 'Settings dialog');
      await p.click('start-mcp-settings', 'MCP servers');
      await p.until(`q('start-mcp-dialog').open && visible(q('start-mcp-json'))`, 'MCP dialog');
      const server = [process.platform === 'win32' ? 'python' : 'python3', path.resolve(__dirname, '../support/mcp_server.py'), 'sources'];
      await p.fill('start-mcp-json', JSON.stringify({mcp: {docs: {type: 'local', timeout: 30000, command: server}}}));
      await p.click('start-mcp-import', 'Import the settings');
      const rediscover = `[...q('start-mcp-servers').querySelectorAll('button')].find(b => visible(b) && text(b) === acMessage('mcp.rediscover'))`;
      await p.until(rediscover, 'docs server listed', 30000);
      await p.run(`${rediscover}.click(); return true;`);
      await p.until(`text(q('start-mcp-servers')).includes('jira_get_issue') || text(q('start-mcp-catalog-status')).match(/\\b2\\b/)`, 'tools discovered', 60000);
      await p.click('start-mcp-close', 'Close MCP servers');
      // Saving moved on to step 2; references are added on step 1.
      if (!await p.run(`return visible(q('start-reference'));`)) await p.click('start-tab-workspace', 'step 1 tab');
      await p.click('start-reference', 'Add a Jira or Confluence reference');
      await p.until(`q('start-source-reference').open`, 'reference dialog');
      await p.choose('start-source-kind', 'jira');
      await p.fill('start-source-id', 'E2E-1');
      await p.click('start-source-add', 'Add the reference');
      await p.until(`q('start-goal').value.includes('[Jira:E2E-1]')`, 'reference in the Goal');
      await p.click('start-mcp-preview', 'Preview imports');
      await p.until(`q('start-mcp-review').open`, 'review opened');
      try { await p.until(`!q('start-mcp-apply').disabled && q('start-mcp-records').querySelector('input:checked')`, 'source read and summarized', 120000); }
      catch (error) { throw Error(`${error.message}: ${await p.run(`return text(q('start-mcp-review')).slice(0, 400);`)}`); }
      await p.click('start-mcp-apply', 'Apply the selected source');
      await p.until(`!q('start-mcp-review').open`, 'source applied', 30000);
      return 'server imported and rediscovered; Jira E2E-1 read, summarized and applied';
    },
  },
  {
    name: 'mcp-applied',
    title: 'S2: finish the Goal that applied Jira E2E-1, then review its applied sources read-only on the completed Goal',
    async run(context) {
      const {dismissAbout, newGoal, plan, run, review} = helpers();
      const p = context.page;
      await dismissAbout(p);
      // A resumed run reopens the app on the first workspace.
      if (await p.text('start-workspace-name') !== THROWAWAY) await row(p, THROWAWAY);
      await named(p, THROWAWAY);
      await p.click('start-tab-workspace', 'step 1 tab');
      await p.click('start-save', 'Save and go to step 2');
      await plan(p);
      await run(p, context);
      // This workspace has its own repository, so the walkthrough's main files are not checked.
      await review(p, context, {});
      await p.click('start-tab-workspace', 'step 1 tab');
      const log = path.join(context.work, 'harness.log'), kinds = () => [...fs.readFileSync(log, 'utf8').matchAll(/^e2e-kind (\S+)$/gm)].map(m => m[1]);
      const seen = kinds().length;
      await p.click('start-mcp-preview', 'Preview imports on the completed Goal');
      await p.until(`q('start-mcp-review').open && text(q('start-mcp-records')).includes('E2E-1')`, 'applied sources shown', 30000);
      const locked = await p.run(`return q('start-mcp-apply').disabled && [...q('start-mcp-records').querySelectorAll('input')].every(n => n.disabled);`);
      if (!locked) throw Error('the completed Goal\'s review is not read-only');
      const sent = kinds().slice(seen);
      if (!sent.includes('mcp_applied') || sent.some(k => k === 'mcp_preview' || k === 'save')) throw Error(`Preview imports sent ${sent.join(', ')}`);
      await p.run(`q('start-mcp-review').close(); return true;`);
      // The next step plans in this workspace again, which a completed Goal no longer can.
      await newGoal(p, 'Rotate the refresh tokens again');
      return `completed Goal reviewed read-only; sent ${sent.join(', ')}`;
    },
  },
];

module.exports = {steps};
