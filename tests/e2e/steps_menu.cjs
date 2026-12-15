// GitHub #1317 S2/S7: what the app menu reaches besides workspaces — Help (release notes, bug report,
// manual, tools guide), plan rules, the messenger, settings export and import, and the cache cleanup.
// Browser and Finder launches are recorded by the e2e_open fixture; messenger posts by the fixture curl.
const fs = require('node:fs');
const path = require('node:path');
const fixtures = require('./fixtures.cjs');
const helpers = () => require('./steps.cjs');

// Clicks a menu item by its message key, inside the group with `group` as its key when given.
async function menuItem(p, key, group) {
  const list = `q('start-workspace-list')`;
  if (await p.run(`const l = ${list}; if (l.hidden) l.replaceChildren(); return l.hidden;`)) await p.click('start-app-menu', 'app menu');
  if (group) {
    const parent = `[...document.querySelectorAll('#start-workspace-list .menu-parent')].find(b => b.textContent.trim().startsWith(acMessage(${JSON.stringify(group)})))`;
    await p.until(`(b => b && (b.getAttribute('aria-expanded') === 'true' || b.click(), true))(${parent})`, `menu group ${group}`);
  }
  const item = `[...document.querySelectorAll('#start-workspace-list [role=menuitem]')].find(b => visible(b) && b.textContent.trim() === acMessage(${JSON.stringify(key)}))`;
  await p.until(`(b => b && (b.click(), true))(${item})`, `menu item ${key}`);
}

// The notice starts with the message's text up to its first placeholder.
const noticeStarts = (p, key, label, ms = 20000) =>
  p.until(`text(q('start-notice')).startsWith(acMessage(${JSON.stringify(key)}, {value1: '\u0001', version: '\u0001'}).split('\u0001')[0].trim())`, label, ms);

async function confirm(p, dialog) {
  await p.clickSelector(`#${dialog} button[value=confirm]`, `${dialog}: confirm`);
  await p.until(`!q(${JSON.stringify(dialog)}).open`, `${dialog} closed`);
}

const steps = [
  {
    name: 'help',
    title: 'S7: Help — release notes and a bug report open in the browser, the manual and tools guide open in the app',
    async run(context) {
      const p = context.page;
      await helpers().dismissAbout(p);
      const before = fixtures.opened(context).length;
      await menuItem(p, 'startup.release_notes', 'startup.menu_help');
      await noticeStarts(p, 'startup.release_notes_opened', 'release notes opened');
      await menuItem(p, 'startup.report_bug', 'startup.menu_help');
      await p.until(`q('start-bug-report').open && q('start-bug-report-files').querySelector('[data-bug-file]')`, 'bug report dialog with log files');
      await p.clickSelector('#start-bug-report button[value=zip]', 'Zip logs and open the issue');
      await noticeStarts(p, 'startup.bug_report_zipped', 'bug report zipped', 30000);
      const opened = fixtures.opened(context).slice(before);
      if (!opened.some(l => l.includes('/releases')) || !opened.some(l => l.includes('issues/new')) || !opened.some(l => l.includes('agentconductor-bug-report-') && !l.includes('issues/new')))
        throw Error(`expected release notes, the issue form and the zip to be opened; got ${JSON.stringify(opened)}`);
      await menuItem(p, 'startup.user_manual', 'startup.menu_help');
      await p.until(`q('start-manual-dialog').open && text(q('start-manual-body')).length > 200`, 'user manual shown');
      await p.clickSelector('#start-manual-dialog button[value=close]', 'close manual');
      await menuItem(p, 'startup.agent_tools_guide', 'startup.menu_help');
      await p.until(`q('start-tools').open`, 'agent tools guide shown');
      await p.clickSelector('#start-tools button[value=close]', 'close tools guide');
      return `${opened.length} launches recorded, manual and tools guide shown`;
    },
  },
  {
    name: 'rules-messenger',
    title: 'S2/S7: workspace plan rules are saved; the messenger sends a test message and saves its webhook',
    async run(context) {
      const p = context.page;
      await helpers().dismissAbout(p);
      const rule = 'Keep every change small.';
      await menuItem(p, 'startup.plan_rules');
      await p.until(`q('start-rules').open`, 'plan rules dialog');
      await p.run(`q('start-rules-workspace').click(); return true;`);
      await p.fill('start-rules-text', rule);
      await confirm(p, 'start-rules');
      await menuItem(p, 'startup.plan_rules');
      await p.until(`q('start-rules').open && q('start-rules-text').value === ${JSON.stringify(rule)}`, 'plan rules kept');
      await p.clickSelector('#start-rules button[value=cancel]', 'close plan rules');
      await menuItem(p, 'startup.messenger');
      await p.until(`q('start-messenger').open`, 'messenger dialog');
      await p.run(`if (!q('start-messenger-enabled').checked) q('start-messenger-enabled').click(); return true;`);
      await p.choose('start-messenger-kind', 'webhook');
      await p.fill('start-messenger-url', 'https://hooks.e2e.invalid/agentconductor');
      await p.click('start-messenger-test', 'Send test message');
      await p.until(`text(q('start-messenger-result')) === acMessage('startup.test_message_sent')`, 'test message sent');
      if (!fixtures.sent(context).some(l => l.includes('hooks.e2e.invalid'))) throw Error('the fixture curl got no test message');
      await confirm(p, 'start-messenger');
      await noticeStarts(p, 'startup.messenger_settings_saved', 'messenger settings saved');
      return 'rules saved, test message delivered, messenger saved';
    },
  },
  {
    name: 'export-import',
    title: 'S2: export the workspace settings to a folder and import them back under a new Goal',
    before(context) { context.pickFolder = path.join(context.work, 'shared'); fs.mkdirSync(context.pickFolder, {recursive: true}); },
    async run(context) {
      const p = context.page;
      await helpers().dismissAbout(p);
      await menuItem(p, 'startup.export_settings', 'startup.menu_workspace');
      await noticeStarts(p, 'startup.exported_commit_it_to_git_to_share_it', 'settings exported');
      if (!fs.readdirSync(context.pickFolder, {recursive: true}).length) throw Error('nothing was exported');
      // A finished Goal is read-only (#997), so its workspace cannot be replaced; import under a new Goal.
      await helpers().newGoal(p, 'Check the imported settings');
      await menuItem(p, 'startup.import_settings', 'startup.menu_workspace');
      await p.until(`q('start-import').open && text(q('start-import-path')) !== ''`, 'import preview');
      // The fixture agents are absolute paths, so the preview warns; Import waits for the acknowledgement.
      await p.until(`text(q('start-import-warnings')).includes('mock_agent')`, 'warning about the absolute fixture paths');
      await p.run(`q('start-import-verified').click(); return true;`);
      await confirm(p, 'start-import');
      await noticeStarts(p, 'startup.shared_settings_imported', 'settings imported');
      // GitHub #1318: the new Goal stays open and editable; the imported Goals are only listed.
      await p.until(`!q('start-goal').readOnly && text(q('start-current-goal')).includes('Check the imported settings')`, 'the new Goal stays open after import');
      delete context.pickFolder;
      return 'exported and imported';
    },
  },
  {
    name: 'cache',
    title: 'S7: Settings lists the disposable cache folders; Clear is offered only when there is something to clear',
    async run(context) {
      const p = context.page;
      await helpers().dismissAbout(p);
      await p.click('start-settings-button', 'Settings');
      await p.until(`q('start-settings').open`, 'Settings dialog');
      await p.click('start-cache-button', 'Clear cache');
      await p.until(`q('start-cache').open && text(q('start-cache-summary')) !== ''`, 'cache preview');
      // Disposable folders come from model and chat queries; with none, clearing stays disabled.
      const items = await p.run(`return text(q('start-cache-paths')) === acMessage('startup.no_disposable_cache_to_clear') ? 0 : text(q('start-cache-paths')).split(' ').length;`);
      if (items) {
        await p.click('start-cache-confirm', 'Clear the reviewed cache');
        await p.until(`text(q('start-cache-feedback')).startsWith(acMessage('startup.cache_cleared'))`, 'cache cleared', 30000);
      } else if (!await p.run(`return q('start-cache-confirm').disabled;`)) throw Error('Clear is enabled with nothing to clear');
      await p.clickSelector('#start-cache button[value=cancel]', 'close cache dialog');
      return items ? 'cache previewed and cleared' : 'nothing to clear; Clear stays disabled';
    },
  },
];

module.exports = {steps, menuItem};
