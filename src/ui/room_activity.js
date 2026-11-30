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
function collapseThinking(events){const out=[];for(const e of events){const last=out.at(-1);if(!thinkingUpdate(e))out.push({event:e});else if(last?.thinking){last.thinking.count++;last.thinking.last=e.seq;last.thinking.at=e.at;}else out.push({thinking:{count:1,first:e.seq,last:e.seq,at:e.at}});}return out;}
function interruptionText(list){if(!list?.length)return '';const last=list.at(-1);return acMessage("room.interrupted_recovered",{value1:list.length,value2:new Date(last.at).toLocaleTimeString(),value3:pretty(last.status)});}
// GitHub #597: the verify card lists each task's integration test like the mock's `.row`s.
function verifyRows(r){const box=document.getElementById('verify-rows'),done=r.tasks.every(x=>x.status==='completed'),text={pass:()=>acMessage("room.verify_pass"),fail:()=>acMessage("room.verify_fail"),run:()=>acMessage("room.verify_run"),wait:()=>acMessage("room.verify_wait")},glyph={pass:'✓',fail:'✕',run:'…',wait:'·'};const rows=r.tasks.map((t,i)=>{const test=r.tests.find(x=>x.task===t.id),state=test?((test.passed??(test.exit_code===0&&!test.timed_out))?'pass':'fail'):done?'run':'wait',row=document.createElement('div'),cell=(cls,label)=>{const c=document.createElement('span');c.className=cls;AC_I18N.label(c,label);return c;};row.className='verify-row';const secs=test?.duration_ms!=null?Math.max(1,Math.round(test.duration_ms/1000)):null,log=document.createElement('button');log.type='button';log.className='verify-log';AC_I18N.label(log,()=>acMessage('room.verify_log'));log.onclick=()=>{selectTask(i);changeTab('logs');};log.hidden=state==='wait';// GitHub #730: duration and the task's log, as in the mock
row.append(cell('n',glyph[state]),cell('t',taskLine(r.plan.tasks[i]?.prompt)||t.id),cell('s',r.plan.tasks[i]?.test_command||'—'),cell('s verify-'+state,()=>text[state]()+(secs?' · '+acMessage('room.verify_seconds',{value1:secs}):'')),log);return row;});box.replaceChildren(...rows);box.hidden=!rows.length;}
// GitHub #598: from approval on the card is the mock's review card: changed files, integration tests, the coordinator's recommendation.
function reviewMode(r){return ['waiting_approval','rejected','approved','completed'].includes(r.state);}
function reviewSummary(r){const box=document.getElementById('review-summary'),on=reviewMode(r)&&!!review&&!!r.candidate;box.hidden=!on;document.getElementById('verify-rows').hidden=on||document.getElementById('verify-rows').hidden;if(!on)return;const stamp=JSON.stringify([snapshot.run_dir,r.state,r.error,r.candidate.commit]);if(reviewSummary.evidence===review&&reviewSummary.stamp===stamp)return;reviewSummary.evidence=review;reviewSummary.stamp=stamp;const list=acResultView.files(review.diff),t=acResultView.tests(review.test_output),good=t.total>0&&t.passed===t.total&&!r.error,el=(tag,cls,label)=>{const e=document.createElement(tag);if(cls)e.className=cls;if(label!==undefined)AC_I18N.label(e,label);return e;},part=(label,value)=>{const st=el('div','st');st.append(el('span','l',label),el('span','v',value));return st;},stat=el('div','stat'),files=el('div','files');stat.append(part(()=>acMessage("room.review_files"),String(list.length)),part(()=>acMessage("room.review_tests"),()=>acMessage("room.review_tests_passed",{value1:t.passed,value2:t.total})),part(()=>acMessage(r.state==='completed'?"room.review_historical_verdict":"room.review_verdict"),()=>r.state==='completed'?acMessage("room.review_approved_historically"):good?acMessage("room.review_recommend"):acMessage("room.review_attention")));for(const f of list)files.append(acResultView.fileRow(f,'div'));if(good)stat.children[1].lastChild.classList.add('ok');box.replaceChildren(stat,files);}
// GitHub #599: the task card names why a task is stopped, like the mock's warn/err block (tool request wait, permission denied).
// GitHub #731: the notice names what the request reaches, as in the mock (the exact input stays in the inspector's tool requests).
function toolAccess(tool,cmd){if(/^(Write|Edit|MultiEdit|NotebookEdit)$/.test(tool))return 'room.access_file_write';if(/\b(npm|pnpm|yarn|pip3?|cargo|brew|gem|go)\s+(install|add|get|i)\b|\bcurl\b|\bwget\b|\bgit\s+(clone|fetch|pull|push)\b|\bWebFetch\b|\bWebSearch\b/.test(tool+' '+cmd))return 'room.access_network';return '';}
function renderNotice(t,agent){const box=document.getElementById('task-notice'),r=snapshot.report,asked=(snapshot.tool_requests||[]).find(q=>q.status==='pending'&&q.context.task===t?.id),denied=t?.status==='permission_denied',blocked=!asked&&!denied&&r.state==='blocked'&&r.latest_review?.verdict==='blocked'&&!(r.latest_review.revisions||[]).length,el=(tag,cls,label)=>{const e=document.createElement(tag);if(cls)e.className=cls;if(label!==undefined)AC_I18N.label(e,label);return e;};box.hidden=!asked&&!denied&&!blocked;if(box.hidden)return;box.className='task-notice '+(asked?'warn':'err');const detail=el('div','task-notice-detail');if(blocked){const retry=el('button','small-button',()=>acMessage('room.notice_retry')),reassign=el('button','small-button',()=>acMessage('room.notice_reassign'));retry.onclick=()=>act({kind:'resume'});reassign.onclick=()=>{inspectorState.open=true;paintInspector();const s=document.getElementById('agent-select');(window.acChoices&&acChoices.buttonFor(s)||s).focus();};detail.append(el('span','',r.latest_review.summary||''),el('div','task-notice-actions',undefined));detail.lastChild.append(retry,reassign);box.replaceChildren(el('b','',()=>acMessage('room.notice_review_blocked')),detail);return;}if(asked){const cmd=toolSummary(asked.request.tool,asked.request.input).fields.find(f=>f.code)?.value||asked.request.tool,access=toolAccess(asked.request.tool,cmd);detail.append(el('code','',cmd),el('span','',()=>(access?' · '+acMessage(access):'')+' · '+acMessage("room.notice_tool_wait")));box.replaceChildren(el('b','',()=>acMessage("room.notice_tool_request",{value1:agentName(agent)})),detail);return;}const waiting=r.plan.tasks.filter(x=>(x.depends_on||[]).includes(t.id)).length;detail.append(el('span','',()=>[t.error,waiting?acMessage("room.notice_waiting_tasks",{value1:waiting}):''].filter(Boolean).join(' · ')));box.replaceChildren(el('b','',()=>acMessage("room.notice_denied")),detail);}
