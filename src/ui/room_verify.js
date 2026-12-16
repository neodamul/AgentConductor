// GitHub #706: the integration verification card is the mock's step 5: the test rows and the coordinator's judgments, a footer with a note,
// Stop and a disabled "wait for verification" button; no tabs, no direction field, no status pill inside the card.
function isVerifying(r) { return r.state === 'running' && r.tasks.length > 0 && r.tasks.every(t => t.status === 'completed'); }
function isFailedVerification(r) { return r.state==='failed'&&r.tasks.length>0&&r.tasks.every(t=>t.status==='completed')&&r.tests.some(t=>!(t.passed??(t.exit_code===0&&!t.timed_out))); }
function verificationHandoff(s) {
  const r=s?.report;
  if(!r||!r.tasks.length||s.phase_automation_pause)return null;
  if(s.job?.state==='running'&&['merge','automatic_merge'].includes(s.job.kind))return 'merging';
  const done=r.tasks.every(t=>t.status==='completed');
  if((s.tool_requests||[]).some(q=>q.status==='pending')&&done)return 'tools';
  if(r.state==='waiting_availability')return 'quota';
  if(isVerifying(r))return 'running';
  if(done&&r.state==='failed')return 'failed';
  if(done&&['blocked','stopped','waiting_tool_approval'].includes(r.state))return 'waiting';
  if(r.state==='waiting_approval'&&r.candidate)return 'review';
  return null;
}

// GitHub #1305: the handoff card folds to its title line; the choice holds for the open Room.
let handoffFolded=false;
function renderVerificationHandoff(s) {
  const kind=verificationHandoff(s), card=$('phase-handoff'), action=$('phase-handoff-action'), toggle=$('phase-handoff-toggle');
  card.hidden=!kind;
  if(!kind)return;
  const fold=()=>{acDisclosure(toggle,!handoffFolded,'room.phase_handoff');$('phase-handoff-detail').hidden=handoffFolded;};
  toggle.onclick=()=>{handoffFolded=!handoffFolded;fold();};
  fold();
  card.dataset.state=kind;
  const r=s.report, v=s.verification, time=v?.started_ms||
    Math.max(0,...r.tasks.map(t=>Number(t.finished_ms)||0));
  const active=v?.stage==='test'?acMessage('room.phase_handoff_integration'):acMessage('room.phase_handoff_verifying');
  const labels = {
    running:['room.phase_handoff_running','room.phase_handoff_running_detail'],
    failed:['room.phase_handoff_failed','room.phase_handoff_failed_detail','room.phase_handoff_failed_action'],
    tools:['room.phase_handoff_tools','room.phase_handoff_tools_detail','room.phase_handoff_tools_action'],
    quota:['room.phase_handoff_quota','room.phase_handoff_quota_detail','room.phase_handoff_quota_action'],
    waiting:['room.phase_handoff_waiting','room.phase_handoff_waiting_detail','room.phase_handoff_waiting_action'],
    merging:['room.phase_handoff_merging','room.phase_handoff_merging_detail'],
    review:['room.phase_handoff_review','room.phase_handoff_review_detail','room.phase_handoff_review_action'],
  };
  const [title, detail, button] = labels[kind];
  AC_I18N.text($('phase-handoff-title'),acMessage(title,
    {active,elapsed:time?formatAge(Date.now()-time):acMessage('room.phase_handoff_just_started')}));
  AC_I18N.text($('phase-handoff-detail'),acMessage(detail));
  const target={failed:'open-review',tools:'open-tools',waiting:'resume',review:'open-review'}[kind];
  action.hidden=!button;
  action.disabled=kind==='waiting'&&$('resume').disabled;
  if(button)AC_I18N.text(action,acMessage(button));
  action.onclick=()=>{
    if(target){$(target).click();return;}
    const waiting=r.tasks.findIndex(t=>t.status==='waiting_availability');
    if(waiting>=0)selectTask(waiting);
    inspectorState.open=true;paintInspector();
    $('schedule').focus();
  };
}

// The Room shows verification failures without changing the worker status used for recovery.
function roomTaskStatus(r, task) {
  if (task.status === 'completed' && r.tests.some(test => test.task === task.id && test.passed === false)) return 'verification_failed';
  return task.status;
}
function taskStatusLabel(status) { return status === 'verification_failed' ? acMessage('room.task_verification_failed') : statusLabel(status); }
function taskStatusTone(status) { return statusTone(status === 'verification_failed' ? 'failed' : status); }
function renderVerifyFooter(r) {
  const card = document.querySelector('#run-screen .room-card'), footer = $('verify-footer');
  const active = coordinatorView && isVerifying(r);
  card.classList.toggle('coordinator-card', !!coordinatorView);
  card.classList.toggle('verifying', active);
  footer.hidden = !active;
  $('verify-judgments').hidden = !active;
  $('verify-stop').disabled = $('stop').disabled;
}
function wireVerifyFooter() { $('verify-stop').onclick = () => $('stop').click(); }
// GitHub #727: a task the CLI refused a tool is the mock's denied card: a note, hand the task to another agent, or resume; no direction field.
function renderDeniedFooter(waiting) {
  const t = task(), on = !coordinatorView && !waiting && t?.status === 'permission_denied';
  $('denied-footer').hidden = !on;
  $('denied-edit-agent').hidden = !(on && t.error?.startsWith('Claude permission policy:') && window.acEditPolicyAgent);
  $('denied-resume').disabled = $('resume').disabled;
  return on;
}
function wireDeniedFooter() {
  $('denied-edit-agent').onclick = () => window.acEditPolicyAgent?.(planTask()?.agent);
  $('denied-resume').onclick = () => $('resume').click();
  $('denied-reassign').onclick = () => { inspectorState.open = true; paintInspector(); const s = $('agent-select'); (window.acChoices && acChoices.buttonFor(s) || s).focus(); };
}
// GitHub #1329: the rail hides the coordinator row (#727), so in the Room the Verify step opens the coordinator card and Tasks returns to the task.
window.acRoomStep = name => { if (!snapshot) return; if (name === 'verify') selectCoordinator(); else if (name === 'tasks' && coordinatorView) selectTask(selected); };
