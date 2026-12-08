// #879: decode JSON string line breaks without interpreting literal paths or structured records as Markdown.
function prettyLogRecord(line) {
  if (line.length > 65536 || !/^\s*[\[{]/.test(line)) return null;
  try {
    const pretty = JSON.stringify(JSON.parse(line), null, 2);
    if (pretty.length > 262144) return null;
    return pretty.replace(/"(?:[^"\\]|\\.)*"/g, token => {
      const text = JSON.parse(token);
      return text.includes('\n') ? '"' + text.split('\n').map(part => JSON.stringify(part).slice(1, -1)).join('\n') + '"' : token;
    });
  } catch { return null; }
}

function rawLogSections(raw) {
  const sections = [], lines = String(raw || '').split('\n');
  let fence;
  for (const [index, line] of lines.entries()) {
    const marker = /^ {0,3}(`{3,}|~{3,})(.*)$/.exec(line);
    let record = null;
    if (fence) {
      if (marker && marker[1][0] === fence[0] && marker[1].length >= fence.length && !marker[2].trim()) fence = undefined;
    } else if (marker) {
      fence = marker[1];
    } else {
      record = prettyLogRecord(line);
    }
    const structured = record !== null;
    const text = (record ?? line) + (index + 1 < lines.length ? '\n' : '');
    const last = sections.at(-1);
    if (last?.structured === structured) last.text += text;
    else if (text) sections.push({ structured, text });
  }
  return sections;
}

const rawLogState = new WeakMap();
function renderRawLog(view, raw, emptyKey) {
  const previous = rawLogState.get(view);
  if (previous && previous.raw === raw && previous.emptyKey === emptyKey) return;
  rawLogState.set(view, { raw, emptyKey });
  if (!raw) { AC_I18N.bind(view, () => acMessage(emptyKey)); return; }
  AC_I18N.replace(view, ...rawLogSections(raw).map(({ structured, text }) => {
    const entry = document.createElement(structured ? 'pre' : 'div');
    entry.className = structured ? 'raw-log-records' : 'raw-log-text';
    entry.textContent = text;
    return entry;
  }));
  if (activeTab === 'logs') formatRawLog(view);
}
function formatRawLog(view) {
  for (const entry of view.querySelectorAll('.raw-log-text:not(.room-markdown)')) {
    window.acMarkdown.set(entry, entry.textContent);
  }
}
// R-120 / DD-129: consecutive thinking updates read as one line; the grouped row uses the last event’s arrival time.
const thinkingUpdate=e=>{const r=e?.payload||{};return r.type==='thinking_tokens'||(r.type==='system'&&r.subtype==='thinking_tokens');};
// GitHub #1178: consecutive provider retries are one row showing the latest attempt.
// GitHub #1189: a refused or unresolved connection means the provider endpoint is down; waiting for the next retry will not fix it.
const providerUnreachable=e=>e?.type==='provider.transport'||/ECONNREFUSED|ENOTFOUND|EHOSTUNREACH/.test(String(e?.message||''));
const retryEvent=e=>e?.payload?.type==='retry';
function collapseThinking(events){const out=[];for(const e of events){const last=out.at(-1);if(retryEvent(e)&&retryEvent(last?.event))last.event=e;else if(!thinkingUpdate(e))out.push({event:e});else if(last?.thinking){last.thinking.count++;last.thinking.last=e.seq;last.thinking.at=e.at;}else out.push({thinking:{count:1,first:e.seq,last:e.seq,at:e.at}});}return out;}
function interruptionText(list){if(!list?.length)return '';const last=list.at(-1);return acMessage("room.interrupted_recovered",{value1:list.length,value2:new Date(last.at).toLocaleTimeString(),value3:pretty(last.status)});}
// GitHub #1159: carry row disclosure and keyboard focus through each poll by task ID.
function verifyRows(r) {
  const box = $('verify-rows'), done = r.tasks.every(t => t.status === 'completed');
  const previous = new Map([...box.children].map(row => [row.dataset.task, row]));
  const active = document.activeElement;
  const statusLabels = {pass:'room.verify_pass', fail:'room.verify_fail', run:'room.verify_run', wait:'room.verify_wait'};
  const glyph = {pass:'✓', fail:'✕', run:'…', wait:'·'};
  let nextFocus;
  const rows = r.tasks.map((task, index) => {
    const test = r.tests.find(t => t.task === task.id);
    const spec = r.plan.tasks.find(t => t.id === task.id);
    const state = test ? ((test.passed ?? (test.exit_code === 0 && !test.timed_out)) ? 'pass' : 'fail') : done ? 'run' : 'wait';
    const secs = test?.duration_ms != null ? Math.max(1, Math.round(test.duration_ms / 1000)) : null;
    const row = node('div', undefined, 'verify-row'), before = previous.get(task.id);
    row.dataset.task = task.id;
    const detail = node('div', undefined, 'verify-detail');
    detail.id = 'verify-detail-' + index;
    const description = spec?.prompt || task.id;
    detail.append(node('div', description), node('code', spec?.test_command?.join(' ') || '—'));
    const toggle = node('button', undefined, 'verify-toggle');
    toggle.type = 'button';
    toggle.setAttribute('aria-controls', detail.id);
    const title = node('span', taskLine(description) || task.id, 't');
    title.title = title.textContent;
    const more = node('span');
    toggle.append(title, more);
    const setOpen = open => {
      detail.hidden = !open;
      acDisclosure(more, open, 'startup.plan_row', toggle);
    };
    setOpen(before?.querySelector('.verify-toggle')?.getAttribute('aria-expanded') === 'true');
    toggle.onclick = () => setOpen(detail.hidden);
    const log = node('button', () => acMessage('room.verify_log'), 'verify-log');
    log.type = 'button';
    log.onclick = () => { selectTask(index); changeTab('logs'); };
    log.hidden = state === 'wait';
    const status = node('span', () => acMessage(statusLabels[state]) +
      (secs ? ' · ' + acMessage('room.verify_seconds', {value1:secs}) : ''), 's verify-' + state);
    row.append(node('span', glyph[state], 'n'), toggle, status, log, detail);
    if (before?.contains(active)) nextFocus = active.classList.contains('verify-log') && !log.hidden ? log : toggle;
    return row;
  });
  AC_I18N.replace(box, ...rows);
  box.hidden = !rows.length;
  if (nextFocus?.isConnected) nextFocus.focus({preventScroll:true});
}
// GitHub #598: from approval on the card is the mock's review card: changed files, integration tests, the coordinator's recommendation.
function reviewMode(r){return ['waiting_approval','rejected','approved','completed'].includes(r.state);}
function reviewSummary(r){const box=document.getElementById('review-summary'),candidate=r.candidate||review?.report?.candidate,on=reviewMode(r)&&!!review&&!!candidate;box.hidden=!on;document.getElementById('verify-rows').hidden=on||document.getElementById('verify-rows').hidden;if(!on)return;const stamp=JSON.stringify([snapshot.run_dir,r.state,r.error,candidate.commit,snapshot.automatic_merge]);if(reviewSummary.evidence===review&&reviewSummary.stamp===stamp)return;reviewSummary.evidence=review;reviewSummary.stamp=stamp;const list=acResultView.files(review.diff),t=acResultView.tests(review.test_output),good=t.total>0&&t.passed===t.total&&!r.error,el=(tag,cls,label)=>{const e=document.createElement(tag);if(cls)e.className=cls;if(label!==undefined)AC_I18N.label(e,label);return e;},part=(label,value)=>{const st=el('div','st');st.append(el('span','l',label),el('span','v',value));return st;},stat=el('div','stat'),files=el('div','files');stat.append(part(()=>acMessage("room.review_files"),String(list.length)),part(()=>acMessage("room.review_tests"),()=>acMessage("room.review_tests_passed",{value1:t.passed,value2:t.total})),part(()=>acMessage(r.state==='completed'?"room.review_historical_verdict":"room.review_verdict"),()=>r.state==='completed'?acMessage(snapshot.automatic_merge?"room.review_merged_automatically":"room.review_approved_historically"):good?acMessage("room.review_recommend"):acMessage("room.review_attention")));
  /* GitHub #1238: a completed run keeps where it was merged; an automatic merge says it had no review round. */
  const extra=[];if(r.state==='completed'){stat.append(part(()=>acMessage("room.review_target"),()=>acMessage("room.review_target_value",{value1:r.branch||'',value2:(candidate.commit||'').slice(0,12)})));if(snapshot.automatic_merge)extra.push(el('p','muted review-auto-note',()=>acMessage("room.review_auto_merged_note")));}for(const f of list)files.append(acResultView.fileRow(f,'div'));if(good)stat.children[1].lastChild.classList.add('ok');box.replaceChildren(stat,...extra,files);}
// GitHub #599: the task card names why a task is stopped, like the mock's warn/err block (tool request wait, permission denied).
// GitHub #731: the notice names what the request reaches, as in the mock (the exact input stays in the inspector's tool requests).
function toolAccess(tool,cmd){if(/^(Write|Edit|MultiEdit|NotebookEdit)$/.test(tool))return 'room.access_file_write';if(/\b(npm|pnpm|yarn|pip3?|cargo|brew|gem|go)\s+(install|add|get|i)\b|\bcurl\b|\bwget\b|\bgit\s+(clone|fetch|pull|push)\b|\bWebFetch\b|\bWebSearch\b/.test(tool+' '+cmd))return 'room.access_network';return '';}
function renderNotice(t,agent){const box=document.getElementById('task-notice'),r=snapshot.report,asked=(snapshot.tool_requests||[]).find(q=>q.status==='pending'&&q.context.task===t?.id),denied=t?.status==='permission_denied',blocked=!asked&&!denied&&r.state==='blocked'&&r.latest_review?.verdict==='blocked'&&!(r.latest_review.revisions||[]).length,el=(tag,cls,label)=>{const e=document.createElement(tag);if(cls)e.className=cls;if(label!==undefined)AC_I18N.label(e,label);return e;};box.hidden=!asked&&!denied&&!blocked;if(box.hidden)return;box.className='task-notice '+(asked?'warn':'err');const detail=el('div','task-notice-detail');if(blocked){const retry=el('button','small-button',()=>acMessage('room.notice_retry')),reassign=el('button','small-button',()=>acMessage('room.notice_reassign'));retry.onclick=()=>act({kind:'resume'});reassign.onclick=()=>{inspectorState.open=true;paintInspector();const s=document.getElementById('agent-select');(window.acChoices&&acChoices.buttonFor(s)||s).focus();};detail.append(el('span','',r.latest_review.summary||''),el('div','task-notice-actions',undefined));detail.lastChild.append(retry,reassign);box.replaceChildren(el('b','',()=>acMessage('room.notice_review_blocked')),detail);return;}if(asked){const cmd=toolSummary(asked.request.tool,asked.request.input).fields.find(f=>f.code)?.value||asked.request.tool,access=toolAccess(asked.request.tool,cmd);detail.append(el('code','',cmd),el('span','',()=>(access?' · '+acMessage(access):'')+' · '+acMessage("room.notice_tool_wait")));box.replaceChildren(el('b','',()=>acMessage("room.notice_tool_request",{value1:agentName(agent)})),detail);return;}const waiting=r.plan.tasks.filter(x=>(x.depends_on||[]).includes(t.id)).length;detail.append(el('span','',()=>[t.error,waiting?acMessage("room.notice_waiting_tasks",{value1:waiting}):''].filter(Boolean).join(' · ')));
  /* GitHub #1230: the CLI refused full access for the agent itself; switching to native_callback stays the operator's choice (DD-131). */
  const refused=/Claude permission policy: /.test(t.error||'')&&/requested full_access|permission_mode_mismatch/.test(t.error||'');
  if(refused&&agent?.parser==='claude'&&agent.permission_mode==='full_access'){const sw=el('button','small-button',()=>acMessage('room.notice_native_callback'));sw.dataset.actionIcon='sliders';sw.onclick=async()=>{if(!await decision(acMessage('room.native_callback_title',{value1:agentName(agent)}),acMessage('room.native_callback_description')))return;resumeAfter='native_callback';if(!await act({kind:'native_callback',agent:agent.id}))resumeAfter=null;};detail.append(el('div','task-notice-actions',undefined));detail.lastChild.append(sw);}
  box.replaceChildren(el('b','',()=>acMessage(refused?"room.notice_permission_refused":"room.notice_denied")),detail);}
