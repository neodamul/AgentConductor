// #927: errors belong to the task card; recovery uses its footer, not a second run banner.
let repairOpen=false,recoveryKey='';
const dismissedLiveWrites = new Set();
function setRoomFooterText(id, text) {
 const el = $(id), slot = el.parentElement;
 slot.hidden = !text;
 if (el.textContent === text) return;
 el.textContent = text;
 el.title = text;
 slot.dataset.full = text;
}
function renderRunContext() {
 const r=snapshot.report,interrupted=$('run-interruptions'),ownership=$('owned-file-warning'),changed=snapshot.owned_changes||[];
 AC_I18N.bind(interrupted,()=>interruptionText(snapshot.interruptions));interrupted.hidden=!snapshot.interruptions?.length;
 const direct = r.direct_workspace && r.plan.workspace_mode === 'shared';
 ownership.hidden = !direct || !changed.length;
 AC_I18N.bind(ownership, () => acMessage('room.owned_edit_detected', {paths:changed.join(', ')}));
 const showWrite = direct && !changed.length && r.state === 'running' && !dismissedLiveWrites.has(snapshot.run_dir);
 setRoomFooterText('live-write-message', showWrite ? acMessage('room.owned_edit_warning',
   {paths:r.plan.tasks.flatMap(t=>t.paths).join(', ')}) : '');
 $('run-context').hidden=[...$('run-context').children].every(e=>e.hidden);
 $('run-diagnostics').hidden=$('run-context').hidden&&$('run-error').hidden;
}
function dismissLiveWriteNotice() {
 dismissedLiveWrites.add(snapshot.run_dir);
 setRoomFooterText('live-write-message', '');
 $('connection').focus({preventScroll:true});
}
function renderRunRecovery(r) {
 // GitHub #1188: an error stored as a raw provider event shows its message.
 // GitHub #1001: an active run (automatic repair resumed it) keeps its previous error as history, not as an operator-action error.
 const active=r.state==='running'||r.tasks.some(t=>t.status==='running');
 const broken=active?null:r.tests.find(x=>!(x.passed??(x.exit_code===0&&!x.timed_out))),failure=active?'':r.error||r.tasks.find(t=>t.status==='failed'&&t.error)?.error||'';
 const key=JSON.stringify([r.state,broken?.task,broken?.output]);if(key!==recoveryKey){recoveryKey=key;repairOpen=false;}
 document.querySelector('#run-screen .room-card').classList.toggle('repair-pending',coordinatorView&&!!broken&&!repairOpen);
 const why=broken?acMessage('room.integration_verification_failed_for',{value1:broken.task,value2:broken.output||acMessage('common.no_output')}):failure?acMessage('room.last_error')+(typeof activityReportText==='function'?activityReportText(String(failure)):String(failure)):'';
 AC_I18N.bind($('run-error'),()=>why);$('run-error').hidden=!why;
 const scope=$('scope-review'),fix=$('fix-integration');scope.hidden=!scopeOffered(snapshot);scope.disabled=!idle();
 fix.hidden=!broken||repairOpen;fix.disabled=!idle();fix.onclick=()=>{repairOpen=true;fixIntegration(broken);renderRunRecovery(snapshot.report);};
 $('run-recovery-footer').hidden=scope.hidden&&fix.hidden;
 renderRunContext();
}
