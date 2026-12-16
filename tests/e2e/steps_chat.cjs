// GitHub #1317 S7: talk to the coordinator and read the team briefings — ask a question, follow the
// link in the answer, start a new conversation, then open the briefing on the Workspace screen and
// in the Agent Room.
const {opened} = require('./fixtures.cjs');
const helpers = () => require('./steps.cjs');

const steps = [
  {
    name: 'chat-briefing',
    title: 'S7: ask the coordinator, follow its link, start over; open the Workspace and Room briefings',
    async run(context) {
      const {dismissAbout, editAgent} = helpers();
      const p = context.page;
      await dismissAbout(p);
      // Chat runs the coordinator read-only; S6 left the phased planner, so switch back.
      await editAgent(p, 'planner', ['plan'], ['plan', '--read-only']);
      if (await p.run(`return document.body.classList.contains('on-run');`)) await p.click('start-tab-workspace', 'step 1 tab');
      await p.click('start-chat-button', 'Open the coordinator chat');
      await p.until(`visible(q('start-chat-input'))`, 'chat open');
      await p.fill('start-chat-input', 'How many tasks are in the plan?');
      await p.click('start-chat-send', 'Send');
      await p.until(`text(q('start-chat-log')).includes('Three tasks')`, 'coordinator answered', 60000);
      await p.run(`q('start-chat-log').querySelector('.chat-markdown a').click(); return true;`);
      for (let end = Date.now() + 10000; !opened(context).some(line => line.includes('https://docs.e2e.invalid/guide'));) {
        if (Date.now() > end) throw Error(`chat link not opened: ${JSON.stringify(opened(context))}`);
        await new Promise(resolve => setTimeout(resolve, 200));
      }
      await p.click('start-chat-new', 'New conversation');
      await p.until(`!text(q('start-chat-log')).includes('Three tasks')`, 'conversation cleared');
      await p.click('start-chat-close', 'Close the chat');
      // The team briefing: from the Workspace heading, then from the Agent Room.
      await p.click('brief-team', 'Workspace briefing');
      await p.until(`q('briefing-dialog').open`, 'Workspace briefing shown');
      await p.run(`q('briefing-dialog').close(); return true;`);
      await p.click('start-tab-tasks', 'step 4 tab opens the Agent Room');
      await p.until(`document.body.classList.contains('on-run') && visible(q('brief-team'))`, 'Room shown');
      await p.click('brief-team', 'Team briefing');
      await p.until(`q('briefing-dialog').open`, 'Room briefing shown');
      await p.run(`q('briefing-dialog').close(); return true;`);
      return 'chatted, followed the link, started over, read both briefings';
    },
  },
];

module.exports = {steps};
