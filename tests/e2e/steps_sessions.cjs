// GitHub #1317 S4: the agent session list — stop a running session from the agent card's Sessions
// dialog (its run stops), then clean up the finished sessions after the confirmation.
const helpers = () => require('./steps.cjs');

async function runState(context, wanted, ms = 60000) {
  for (let end = Date.now() + ms, state; !wanted.includes(state = (await context.state()).run_state);) {
    if (Date.now() > end) throw Error(`run state stayed ${state}, wanted ${wanted.join(' or ')}`);
    await new Promise(resolve => setTimeout(resolve, 200));
  }
}

const steps = [
  {
    name: 'goal10-sessions',
    title: 'S4: stop a running session from the agent\'s Sessions dialog, then clean up finished sessions',
    async run(context) {
      const {dismissAbout, editAgent, newGoal, plan} = helpers();
      const p = context.page;
      await dismissAbout(p);
      await editAgent(p, 'mock', ['task-hold', '{model}']);
      await newGoal(p, 'Hold the files for the session list');
      await plan(p);
      await p.click('start-run', 'Approve and run');
      await runState(context, ['running']);
      await p.click('rail-tab-agents', 'Agents rail tab');
      const chip = `[...document.querySelectorAll('[data-sessions="mock"]')].find(visible)`;
      await p.until(chip, 'mock sessions chip');
      await p.run(`${chip}.click(); return true;`);
      await p.until(`q('start-agent-sessions').open`, 'Sessions dialog');
      const stop = `[...q('start-agent-sessions-list').querySelectorAll('.session-row')].map(r => r.querySelector('button')).find(b => b && !b.disabled && text(b) === acMessage('sessions.stop'))`;
      await p.until(stop, 'a running session offers Stop', 30000);
      await p.run(`${stop}.click(); return true;`);
      await runState(context, ['stopped'], 60000);
      await p.until(`!q('start-agent-sessions-clean-finished').disabled`, 'Clean up finished offered', 30000);
      await p.click('start-agent-sessions-clean-finished', 'Clean up finished sessions');
      await p.until(`visible(q('start-agent-sessions-confirm'))`, 'clean-up confirmation');
      const before = await p.run(`return q('start-agent-sessions-list').querySelectorAll('.session-row').length;`);
      await p.click('start-agent-sessions-confirm-ok', 'confirm clean-up');
      await p.until(`q('start-agent-sessions-list').querySelectorAll('.session-row').length < ${before}`, 'finished sessions removed', 30000);
      await p.click('start-agent-sessions-close', 'Close the Sessions dialog');
      return `stopped a running session and cleaned ${before} listed sessions down`;
    },
  },
];

module.exports = {steps};
