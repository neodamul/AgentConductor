// GitHub #1317 S8 failures: a task hits its account usage limit and the operator schedules the
// resume, and the run finishes on its own; a run whose task fails takes a coordinator request.
const helpers = () => require('./steps.cjs');
const {runState} = require('./steps_room.cjs');

const steps = [
  {
    name: 'quota-schedule',
    title: 'S8: usage limit, scheduled resume, merge',
    async run(context) {
      const {dismissAbout, editAgent, newGoal, plan, review} = helpers();
      const p = context.page;
      await dismissAbout(p);
      // quota-once: each task's first attempt reports usage_limit_reached with no reset time.
      await editAgent(p, 'mock', ['quota-once']);
      await newGoal(p, 'Write the files after the usage limit');
      await plan(p);
      await p.click('start-run', 'Approve and run');
      await runState(context, ['waiting_availability'], 120000);
      // A waiting task takes a manual resume time; the availability timer resumes the run then.
      const waiting = `[...document.querySelectorAll('#sessions .session-choice')].find(b => visible(b) && !b.closest('.final-step'))`;
      // The run can reach waiting_availability before the Room has opened.
      await p.until(`(b => b && (b.click(), true))(${waiting})`, 'waiting task in the Room', 30000);
      const toggle = `[...document.querySelectorAll('.inspector-switch')].find(visible)`;
      if (!await p.run(`return visible(q('schedule'));`)) await p.until(`(b => b && (b.click(), true))(${toggle})`, 'title-bar inspector switch');
      await p.until(`!q('schedule').disabled`, 'schedule offered');
      const at = await p.run(`const d = new Date(Date.now() + 10000), z = n => String(n).padStart(2, '0');
        return d.getFullYear() + '-' + z(d.getMonth() + 1) + '-' + z(d.getDate()) + 'T' + z(d.getHours()) + ':' + z(d.getMinutes()) + ':' + z(d.getSeconds());`);
      await p.fill('resume-at', at);
      await p.click('schedule', 'Schedule the resume');
      const refused = await p.until(`!q('notice').hidden && q('notice').classList.contains('error') && text(q('notice'))`, 'schedule job ended', 5000).catch(() => '');
      if (refused) throw Error(`schedule refused: ${refused}`);
      await runState(context, ['waiting_approval'], 180000);
      await p.until(`visible(q('review-primary'))`, 'review shown', 60000);
      await review(p, context, {'two.txt': /implemented\n$/});
      return `resume scheduled for ${at}, merged`;
    },
  },
  {
    name: 'coordinator-request',
    title: 'S8: a task fails; the Verify step opens the coordinator, which takes a request',
    async run(context) {
      const {dismissAbout, editAgent, newGoal, plan} = helpers();
      const p = context.page;
      await dismissAbout(p);
      // `fail` exits 7 at once, so every task fails and the run stops as failed.
      await editAgent(p, 'mock', ['fail']);
      await newGoal(p, 'Write the files with a CLI that always fails');
      await plan(p);
      await p.click('start-run', 'Approve and run');
      await runState(context, ['failed'], 180000);
      // GitHub #1329: the rail lists only tasks; the Verify step opens the coordinator card, whose
      // composer takes a request while the run is not running.
      await p.until(`visible(q('start-tab-verify')) && !q('start-tab-verify').disabled`, 'Verify step offered', 30000);
      await p.click('start-tab-verify', 'Open the coordinator');
      await p.until(`visible(q('feedback')) && q('feedback').placeholder.includes(acMessage('room.send_a_request_to_the_coordinator'))`, 'coordinator composer', 30000);
      await p.fill('feedback', 'Keep every file to one line.');
      await p.until(`!q('send-feedback').disabled`, 'coordinator request enabled');
      await p.click('send-feedback', 'Send the coordinator request');
      await p.until(`text(q('notice')).includes(acMessage('room.coordinator_request_sent'))`, 'coordinator request sent', 60000);
      return 'task failed, coordinator request sent from the Verify step';
    },
  },
];

module.exports = {steps};
