const setup = require('../coordinator_activity_fixture.cjs');
const file = 'docs/design/activity-coordinator-report/preview.html';
const open = "document.getElementById('start-tab-tasks').click()";
const theme = process.env.PARITY_THEME === 'dark' ? 'dark' : 'light';
module.exports = [
  ['report', '#report', '#activity-report', ['borderLeftWidth','borderLeftColor','backgroundColor','borderTopLeftRadius','paddingLeft','paddingTop']],
  ['title', '#report-title', '#activity-report-title', ['fontSize','fontWeight']],
  ['kind', '.report-kind', '#activity-report-kind', ['fontSize','backgroundColor','color','borderTopLeftRadius']],
  ['report-body', '.report-body', '#activity-report-body', ['fontSize','lineHeight']],
  // GitHub #1217: the report fold uses the shared disclosure chevron.
  ['report-toggle', '#report-toggle', '#activity-report-toggle', ['backgroundColor','color','borderTopLeftRadius','borderTopWidth','paddingTop'], ['width','height']],
  ['timeline-title', '.timeline-head h3', '#activity-log-title', ['fontSize','fontWeight']],
  ['judgment', '.ev.judgment', '#activity .activity-judgment', ['borderLeftWidth','borderLeftColor','paddingLeft','paddingTop']],
  ['time', '.ev.judgment time', '#activity .activity-judgment time', ['fontSize','fontFamily']],
].map(([name,mock,app,props,box=[]])=>({
  name:'coordinator-activity-'+name, props, keys:[...props,...box], pixel:false,
  mock:{file,run:`document.querySelector('[data-theme-set="${theme}"]').click()`,selector:mock},
  app:{setup,run:open,selector:app}
}));
