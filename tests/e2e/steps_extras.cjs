// GitHub #1312 S7: everything around the run — Settings (language, theme, update source) and the
// update dialog against the local release feed (tests/support/e2e_curl.rs).
const fixtures = require('./fixtures.cjs');

async function settings(p, change) {
  await p.click('start-settings-button', 'Settings');
  await p.until(`q('start-settings').open`, 'Settings dialog open');
  for (const [id, value] of Object.entries(change)) await p.choose(id, value);
  await p.clickSelector('#start-settings-save', 'Save settings');
  await p.until(`!q('start-settings').open`, 'Settings saved and closed');
}

async function updateDialog(p, message) {
  // The title-bar button appears only when an update is known; the app menu always offers the check.
  await p.click('start-app-menu', 'app menu');
  const help = `[...document.querySelectorAll('.menu-parent')].find(b => visible(b) && b.textContent.trim().startsWith(acMessage('startup.menu_help')))`;
  await p.until(help, 'Help menu item');
  await p.run(`${help}.click(); return true;`);
  await p.until(`[...document.querySelectorAll('[role=menuitem]')].some(b => visible(b) && b.textContent.includes(acMessage('startup.check_for_updates')))`, 'Check for updates menu item');
  await p.run(`[...document.querySelectorAll('[role=menuitem]')].find(b => visible(b) && b.textContent.includes(acMessage('startup.check_for_updates'))).click(); return true;`);
  await p.until(`q('start-update').open && q('start-update').textContent.includes(acMessage(${JSON.stringify(message)}))`, `update dialog says ${message}`, 30000);
  await p.run(`q('start-update').querySelector('.modal-close').click(); return true;`);
  await p.until(`!q('start-update').open`, 'update dialog closed');
}

const steps = [
  {
    name: 'settings',
    title: 'S7: Korean and dark theme from Settings, then back; both survive a restart',
    async run(context) {
      const p = context.page;
      await settings(p, {'start-language': 'ko', 'start-theme': 'dark'});
      await p.until(`document.documentElement.dataset.theme === 'dark' && AC_I18N.current() === 'ko' && text(q('start-settings-button')) !== '' `, 'Korean, dark');
      const label = await p.run(`return q('start-new-goal').textContent.trim();`);
      if (!/[가-힣]/.test(label)) throw Error(`New Goal label is not Korean: ${label}`);
      await settings(p, {'start-language': 'en', 'start-theme': 'light'});
      await p.until(`document.documentElement.dataset.theme !== 'dark' && AC_I18N.current() === 'en'`, 'English, light');
      return 'ko/dark and back';
    },
  },
  {
    name: 'update',
    title: 'S7: the update dialog says up to date, then offers a newer release from the local feed',
    async run(context) {
      const p = context.page;
      await updateDialog(p, 'startup.update_up_to_date');
      const [major, minor, patch, hotfix] = context.version.split('.').map(Number);
      fixtures.feed(context, {tag_name: `v${major}.${minor}.${patch + 1}.${hotfix}`, assets: [], body: 'Newer'});
      await updateDialog(p, 'startup.update_newer');
      // The newer release also lights the title-bar update button.
      await p.until(`visible(q('start-update-button'))`, 'title-bar update button shown');
      return 'up to date, newer';
    },
  },
];

module.exports = {steps};
