// GitHub #1317 S4: run controls in the Agent Room — stop a running Goal with a reason, move a stopped
// task to another agent and set its effort, resume, and see the moved task finish on its new agent.
const helpers = () => require('./steps.cjs');

const taskRow = file => `[...document.querySelectorAll('#sessions .session-choice')].find(b => visible(b) && !b.closest('.final-step') && text(b).includes(${JSON.stringify(file)}))`;

async function runState(context, wanted, ms = 60000) {
  for (let end = Date.now() + ms, state; !wanted.includes(state = (await context.state()).run_state);) {
    if (Date.now() > end) throw Error(`run state stayed ${state}, wanted ${wanted.join(' or ')}`);
    await new Promise(resolve => setTimeout(resolve, 200));
  }
}

const steps = [
  {
    name: 'goal5-controls',
    title: 'S4: stop a running Goal with a reason, reassign a task and set its effort, resume, then merge',
    async run(context) {
      const {dismissAbout, addAgent, editAgent, plan, review} = helpers();
      const p = context.page;
      await dismissAbout(p);
      await editAgent(p, 'mock', ['task-hold']);
      await addAgent(p, context, {id: 'helper', args: ['task']});
      // The open Goal is the new one from the import step; give it its objective and plan it.
      if (!await p.run(`return visible(q('start-goal'));`)) await p.click('start-tab-workspace', 'step 1 tab');
      await p.fill('start-goal', 'Extend the files under control');
      await p.click('start-save', 'Save and go to step 2');
      await plan(p);
      await p.click('start-run', 'Approve and run');
      await runState(context, ['running']);
      await p.until(`visible(q('stop')) && !q('stop').disabled`, 'Stop offered while running', 30000);
      await p.click('stop', 'Stop the run');
      try { await p.until(`q('decision-dialog').open && visible(q('dialog-reason'))`, 'stop asks for a reason'); }
      catch (error) { throw Error(`${error.message}; errors: ${JSON.stringify(await p.errors())}; stops: ${await p.run(`return document.querySelectorAll('#stop').length + ' ' + typeof q('stop').onclick + ' dialogs ' + [...document.querySelectorAll('dialog[open]')].map(d => d.id) + ' notice ' + text(q('notice')) + '|' + text(q('start-notice'));`)}`); }
      await p.fill('dialog-reason', 'Checking the plan before it goes on.');
      await p.click('dialog-confirm', 'confirm stop');
      await runState(context, ['stopped']);
      await p.until(taskRow('three.txt'), 'task three.txt in the rail');
      await p.run(`${taskRow('three.txt')}.click(); return true;`);
      await p.until(`text(q('selected-agent')).includes('three.txt') && !q('reassign').disabled`, 'three.txt selected and movable');
      await p.choose('agent-select', 'helper');
      await p.click('reassign', 'Reassign to helper');
      await p.until(`text(q('selected-agent')).includes('helper')`, 'three.txt now on helper');
      await p.click('set-effort', 'Set effort');
      await p.until(`!q('resume').disabled`, 'Resume offered');
      await p.click('resume', 'Resume');
      await runState(context, ['waiting_approval'], 180000);
      await p.until(`visible(q('review-primary'))`, 'review shown', 60000);
      await review(p, context, {'three.txt': 'implemented\n'});
      return 'stopped, reassigned, resumed, merged';
    },
  },
];

module.exports = {steps};
