// GitHub #1317 S7: install an update — the newer release in the local feed carries this platform's
// archive; Apply first lists the work it would leave behind (discarded after a confirmation), then
// downloads, which the fixture curl refuses, so the app reports the failure and is not replaced.
const fs = require('node:fs');
const path = require('node:path');
const fixtures = require('./fixtures.cjs');
const helpers = () => require('./steps.cjs');

const steps = [
  {
    name: 'update-apply',
    title: 'S7: apply a newer release; discard the retained work it lists, then see the refused download reported',
    // D5: the leftover start-job record a crash leaves, so Apply always has work to discard.
    before(context) { context.data.retained = fixtures.retainedJob(context); },
    async run(context) {
      const {dismissAbout} = helpers();
      const p = context.page;
      await dismissAbout(p);
      const [major, minor, patch, hotfix] = context.version.split('.').map(Number);
      const tag = `v${major}.${minor}.${patch + 1}.${hotfix}`;
      fixtures.feed(context, {tag_name: tag, body: 'Newer', assets: [
        {name: `agentconductor-aarch64-apple-darwin-${tag}.zip`, browser_download_url: 'https://downloads.e2e.invalid/app.zip'},
        {name: `agentconductor-x86_64-pc-windows-msvc-${tag}.zip`, browser_download_url: 'https://downloads.e2e.invalid/app-windows.zip'},
        {name: 'SHA256SUMS', browser_download_url: 'https://downloads.e2e.invalid/SHA256SUMS'}]});
      await p.until(`visible(q('start-update-button'))`, 'title-bar update button', 60000);
      await p.click('start-update-button', 'Update');
      await p.until(`q('start-update').open && visible(q('start-update-apply')) && !q('start-update-apply').disabled`, 'Apply offered', 30000);
      await p.click('start-update-apply', 'Apply the update');
      const discard = `[...q('start-update-retained').querySelectorAll('button')].find(b => visible(b) && !b.disabled)`;
      const listed = await p.until(`!q('start-update-preflight').hidden && ${discard} ? 'retained' : (text(q('start-update')).match(/fail|refus|error|could not/i) ? 'failed' : '')`, 'Apply answered', 60000);
      let discarded = 0;
      while (await p.run(`return !q('start-update-preflight').hidden && !!${discard};`)) {
        await p.run(`${discard}.click(); return true;`);
        await p.until(`text(q('start-update-retained')).includes(acMessage('startup.update_confirm_discard_job'))`, 'discard asks to confirm');
        await p.run(`${discard}.click(); return true;`);
        await new Promise(resolve => setTimeout(resolve, 1500));
        if (++discarded > 10) throw Error(`retained work keeps coming back: ${await p.text('start-update-retained')}`);
      }
      if (!discarded) throw Error(`Apply listed no retained work to discard (${listed})`);
      if (!fs.existsSync(path.join(context.data.retained, 'update-discard.json'))) throw Error('the discard left no update-discard.json');
      await p.click('start-update-apply', 'Apply the update again');
      const failure = await p.until(`text(q('start-update')).match(/fail|refus|error|could not|exit/i)?.[0]`, 'refused download reported', 120000);
      return `${listed}: discarded ${discarded} retained job(s); download ${failure}`;
    },
  },
  {
    name: 'cache-clear',
    title: 'S7: after a second chat question, Settings clears the earlier finished chat job',
    async run(context) {
      const p = context.page;
      await helpers().dismissAbout(p);
      if (await p.run(`return q('start-update').open;`)) await p.run(`q('start-update').querySelector('.modal-close').click(); return true;`);
      // The newest chat job stays protected; one more question leaves the earlier one disposable.
      await p.click('start-chat-button', 'Open the coordinator chat');
      await p.until(`visible(q('start-chat-input'))`, 'chat open');
      await p.fill('start-chat-input', 'Anything else?');
      await p.click('start-chat-send', 'Send');
      await p.until(`text(q('start-chat-log')).includes('Three tasks')`, 'coordinator answered', 60000);
      await p.click('start-chat-close', 'Close the chat');
      await p.click('start-settings-button', 'Settings');
      await p.until(`q('start-settings').open`, 'Settings dialog');
      await p.click('start-cache-button', 'Clear cache');
      await p.until(`q('start-cache').open && text(q('start-cache-summary')) !== ''`, 'cache preview');
      const listed = await p.text('start-cache-paths');
      if (listed === await p.run(`return acMessage('startup.no_disposable_cache_to_clear');`)) throw Error('the earlier chat job is not listed as disposable');
      await p.click('start-cache-confirm', 'Clear the reviewed cache');
      await p.until(`text(q('start-cache-feedback')).startsWith(acMessage('startup.cache_cleared'))`, 'cache cleared', 30000);
      await p.clickSelector('#start-cache button[value=cancel]', 'close cache dialog');
      return `cleared ${listed.split(" ").filter(Boolean).length} listed path(s)`;
    },
  },
];

module.exports = {steps};
