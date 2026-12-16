// GitHub #1317 S2: a built-in provider's model list is discovered from its CLI. The mock CLI answers
// `--version` and `models` like OpenCode (tests/support/mock_protocol.rs), so a copy named opencode in
// the e2e bin folder stands in for it.
const fs = require('node:fs');
const path = require('node:path');
const fixtures = require('./fixtures.cjs');
const helpers = () => require('./steps.cjs');

const steps = [
  {
    name: 'discover-models',
    title: 'S2: add an OpenCode agent on the mock CLI and discover its models',
    async run(context) {
      const {dismissAbout} = helpers();
      const p = context.page;
      await dismissAbout(p);
      const mock = fixtures.agent(context), opencode = path.join(path.dirname(mock), path.basename(mock).replace('mock_agent', 'opencode'));
      fs.copyFileSync(mock, opencode);
      await p.click('rail-tab-agents', 'Agents rail tab');
      await p.click('start-add', 'Add agent');
      await p.until(`q('start-agent-dialog').open`, 'agent dialog open');
      await p.choose('start-provider', 'opencode');
      await p.fill('start-agent-id', 'opencode-e2e');
      // The dialog fills the first opencode it finds (an installed one wins); point it at the mock.
      await p.until(`q('start-args').value.trim().startsWith('[')`, 'OpenCode arguments filled', 30000);
      await p.fill('start-executable', opencode);
      await p.click('start-agent-apply', 'save agent opencode-e2e');
      await p.until(`!q('start-agent-dialog').open`, 'agent saved');
      const card = `[...document.querySelectorAll('.startup-profile[data-agent="opencode-e2e"]')].find(visible)`;
      await p.until(`(b => b && !b.disabled && (b.click(), true))([...(${card}?.querySelectorAll('button') || [])].find(b => b.textContent.includes(acMessage('startup.models'))))`, 'Models button', 60000);
      for (let end = Date.now() + 60000; ;) {
        const agent = (await context.state()).config.profiles.find(a => a.id === 'opencode-e2e');
        if (agent?.catalog?.models?.join() === 'local/one,local/two') break;
        if (Date.now() > end) throw Error(`no discovered models: ${JSON.stringify(agent?.catalog)}`);
        await new Promise(resolve => setTimeout(resolve, 500));
      }
      return 'local/one and local/two discovered';
    },
  },
];

module.exports = {steps};
