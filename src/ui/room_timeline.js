// #1124: a task or coordinator view has its own scroll position and unread rows.
let activityCurrent = null, activityRun, activitySeenTimer;
const activityViews = new Map(), activityFolds = new Map();
const activityTime = at => Number.isFinite(at) && at > 0 && Number.isFinite(new Date(at).getTime());

function activityClock(at, short = false) {
  const time = node('time', '—', 'event-seq');
  if (!activityTime(at)) {
    time.title = acMessage('room.activity_unknown_time');
    return time;
  }
  const date = new Date(at), locale = AC_I18N.current();
  time.textContent = date.toLocaleTimeString(locale, {
    hour:'2-digit', minute:'2-digit', ...(short ? {} : {second:'2-digit'}), hourCycle:'h23'
  });
  time.dateTime = date.toISOString();
  time.title = date.toLocaleString(locale, {dateStyle:'full', timeStyle:'long'});
  return time;
}

function activityAge(at) {
  if (!activityTime(at)) return '';
  const minutes = Math.floor(Math.max(0, Date.now() - at) / 60000);
  if (!minutes) return acMessage('room.activity_just_now');
  const formatter = new Intl.RelativeTimeFormat(AC_I18N.current(), {numeric:'always'});
  if (minutes < 60) return formatter.format(-minutes, 'minute');
  if (minutes < 1440) return formatter.format(-Math.floor(minutes / 60), 'hour');
  return formatter.format(-Math.floor(minutes / 1440), 'day');
}

function activityRow(id, at, el, judgment = false) {
  if (el.classList.contains('event')) el.firstElementChild.replaceWith(activityClock(at));
  if (judgment) {
    el.classList.add('activity-judgment');
    el.querySelector('.event-head').append(node('span', acMessage('room.coordinator'), 'activity-judgment-tag'));
  }
  return {id, at, el};
}

function activityFoldKey() {
  return 'ac.activity.fold:' + (snapshot.phase?.goal_root || snapshot.run_dir);
}

// GitHub #1188: runs recorded before the fix stored a provider error as its raw JSON event; the report shows its message.
function activityReportText(text) {
  if (typeof text !== 'string' || !text.trimStart().startsWith('{')) return text;
  try {
    const e = JSON.parse(text), m = [e.error?.message, e.message, e.error, e.api_error].find(v => typeof v === 'string' && v);
    return m || text;
  } catch { return text; }
}

// GitHub #1305: a failure the run has moved past (tasks restarted or verification started after it) is history.
function activityReportStale(report) {
  const r = snapshot?.report;
  if (!coordinatorView || !report || !r || r.state !== 'running' || report.kind === 'review' || report.kind === 'completed') return false;
  const since = Math.max(Number(snapshot.verification?.started_ms) || 0, ...r.tasks.map(t => Number(t.started_ms) || 0));
  return !Number.isFinite(report.at) || report.at < since;
}

function renderActivityReport(reports, state) {
  const report = reports.at(-1), card = $('activity-report');
  card.hidden = !report;
  state.report = report;
  if (!report) return;
  const history = reports.slice(0,-1).reverse(), kind = report.kind, stale = activityReportStale(report);
  card.classList.toggle('is-error', !stale && kind !== 'review' && kind !== 'completed');
  AC_I18N.text($('activity-report-kind'), acMessage(stale ? 'room.activity_report_earlier' : kind === 'review' ? 'room.activity_report_review' :
    kind === 'completed' ? 'room.activity_report_complete' :
    kind === 'verification_failed' ? 'room.activity_report_failed' : 'room.activity_report_error'));
  const body = $('activity-report-body');
  window.acMarkdown.set(body, activityReportText(report.text));
  const summary = $('activity-report-summary');
  summary.textContent = taskLine(activityReportText(report.text));
  summary.title = summary.textContent;
  $('activity-report-foot').hidden = history.length === 0;
  $('activity-history-clocks').replaceChildren(...history.slice(0,3).flatMap((item,i) =>
    i ? [' · ',activityClock(item.at,true)] : [activityClock(item.at,true)]));
  $('activity-report-history').replaceChildren(...history.map(item => {
    const el = node('article');
    el.append(activityClock(item.at), narrative(activityReportText(item.text)));
    return el;
  }));
  const foldKey = activityFoldKey();
  const fold = next => {
    // GitHub #1217: the shared disclosure chevron, state and label.
    acDisclosure($('activity-report-toggle'), !next, 'room.activity_report');
    $('activity-report-content').hidden = next;
    summary.hidden = !next;
  };
  // Some desktop WebViews deny storage access. The Room still owns the active fold.
  if (!activityFolds.has(foldKey)) {
    let saved = false;
    try { saved = window.localStorage.getItem(foldKey) === 'true'; } catch {}
    activityFolds.set(foldKey, saved);
  }
  // A stale report starts folded so the current state has the room; opening it is not remembered.
  if (!stale) state.staleOpen = false;
  fold(stale ? !state.staleOpen : activityFolds.get(foldKey));
  $('activity-report-toggle').onclick = () => {
    if (stale) { state.staleOpen = !state.staleOpen; fold(!state.staleOpen); activityScheduleSeen(); return; }
    const next = !activityFolds.get(foldKey);
    activityFolds.set(foldKey, next);
    fold(next);
    try { window.localStorage.setItem(foldKey, String(next)); } catch {}
    activityScheduleSeen();
  };
  const historyToggle = $('activity-history-toggle');
  const openHistory = () => {
    historyToggle.setAttribute('aria-expanded', String(state.historyOpen));
    AC_I18N.text(historyToggle, acMessage('room.activity_earlier_reports', {count:history.length}) + (state.historyOpen ? ' ▴' : ' ▾'));
    $('activity-report-history').hidden = !state.historyOpen;
  };
  historyToggle.onclick = () => { state.historyOpen = !state.historyOpen; openHistory(); };
  openHistory();
  activityRefreshReportTime(report);
}

function activityRefreshReportTime(report) {
  const age = activityAge(report.at), time = $('activity-report-time'), key = [report.at, age, AC_I18N.current()].join('|');
  if (time.dataset.key === key) return;
  time.dataset.key = key;
  time.replaceChildren(activityClock(report.at), ...(age ? [' · ', age] : []));
}

function activityVisible(el, root = null) {
  if (document.hidden || activeTab !== 'activity' || el.hidden || !el.getClientRects().length) return false;
  const rect = el.getBoundingClientRect(), clip = root?.getBoundingClientRect();
  const top = Math.max(0, clip?.top ?? 0), bottom = Math.min(innerHeight, clip?.bottom ?? innerHeight);
  const visible = Math.min(rect.bottom,bottom) - Math.max(rect.top,top);
  return rect.height > 0 && visible >= Math.min(rect.height, 18);
}

function activityRefreshUnread(mark = false) {
  const state = activityCurrent, log = $('activity');
  if (!state || roomStopped || !$('activity-view').getClientRects().length || activeTab !== 'activity') return;
  const nearBottom = log.scrollHeight - log.scrollTop - log.clientHeight < 5;
  const divider = log.querySelector('.activity-new-divider');
  let first, below = 0;
  const bottom = log.getBoundingClientRect().bottom;
  for (const {id,el} of state.rows) {
    if (mark && state.unread.has(id) && activityVisible(el,log)) state.unread.delete(id);
    const fresh = state.unread.has(id);
    if (el.classList.contains('is-fresh') !== fresh) {
      el.classList.toggle('is-fresh',fresh);
      const clock = el.querySelector('time');
      if (fresh) clock?.append(node('small',acMessage('room.activity_just_now')));
      else clock?.querySelector('small')?.remove();
    }
    if (fresh) {
      first ||= el;
      if (el.getBoundingClientRect().top >= bottom - 1) below++;
    }
  }
  if (!first) divider?.remove();
  else if (divider?.nextElementSibling !== first) {
    const next = divider || node('div', acMessage('room.activity_new_from_here'), 'activity-new-divider');
    log.insertBefore(next, first);
  }
  if (nearBottom && mark) log.scrollTop = log.scrollHeight;
  const jump = $('activity-jump');
  jump.hidden = below === 0;
  if (below) AC_I18N.text(jump, acMessage('room.activity_jump_new', {count:below}) + ' ↓');
  if (state.report) {
    if (mark && activityVisible($('activity-report').firstElementChild)) state.reportUnread = false;
    $('activity-report-new').hidden = !state.reportUnread;
    $('activity-report').classList.toggle('is-new', state.reportUnread);
  }
}

function activityScheduleSeen() {
  clearTimeout(activitySeenTimer);
  if (activeTab === 'activity' && !document.hidden && activityCurrent && !roomStopped) {
    activitySeenTimer = setTimeout(() => activityRefreshUnread(true), 900);
  }
}

function renderActivityTimeline(view, data, reports, buildRows) {
  if (activityRun !== snapshot.run_dir) {
    activityRun = snapshot.run_dir;
    activityCurrent = null;
    activityViews.clear();
  }
  const log = $('activity'), previous = activityCurrent;
  const state = activityViews.get(view) || {known:new Set(), unread:new Set(), rows:[], scroll:Infinity};
  const changedView = previous !== state;
  const locale = AC_I18N.current(), reportStamp = JSON.stringify([locale, reports, activityReportStale(reports.at(-1))]);
  const stamp = JSON.stringify([locale, data, reportStamp]);
  if (!changedView && stamp === state.stamp) return;
  const visible = log.clientHeight > 0;
  if (changedView && previous && visible) previous.scroll = log.scrollTop;
  const scroll = changedView || !visible ? state.scroll : log.scrollTop;
  const bottom = changedView || !visible ? state.scroll === Infinity : log.scrollHeight - log.scrollTop - log.clientHeight < 32;
  const initial = !state.stamp;
  const rows = buildRows().sort((a,b) => (a.at || 0) - (b.at || 0));
  for (const {id,at,el} of rows) {
    if (el.classList.contains('event') && !state.known.has(id) && (!initial || (activityTime(at) && Date.now()-at<60000))) state.unread.add(id);
  }
  state.known = new Set(rows.map(row => row.id));
  state.unread = new Set([...state.unread].filter(id => state.known.has(id)));
  const report = reports.at(-1);
  if (report && state.report?.seq !== report.seq) state.reportUnread = !initial || (activityTime(report.at) && Date.now()-report.at<60000);
  state.stamp = stamp;
  state.rows = rows;
  activityViews.set(view,state);
  activityCurrent = state;
  if (changedView || reportStamp !== state.reportStamp) renderActivityReport(reports,state);
  state.reportStamp = reportStamp;
  AC_I18N.replace(log,...rows.map(row => row.el));
  AC_I18N.text($('activity-log-count'),acMessage('room.activity_log_count',{count:rows.filter(row => row.el.classList.contains('event')).length}));
  state.scroll = bottom ? Infinity : scroll;
  if (visible) activityTimelineShown();
}

function activityTimelineShown() {
  const log = $('activity'), state = activityCurrent;
  if (!state || !log.clientHeight) return;
  log.scrollTop = state.scroll === Infinity ? log.scrollHeight : state.scroll;
  activityRefreshUnread();
  if (state.scroll === Infinity) log.scrollTop = log.scrollHeight;
  activityScheduleSeen();
}

function activityTimelineOpened() {
  const log = $('activity');
  log.onscroll = () => {
    if (!activityCurrent || !log.clientHeight) return;
    activityCurrent.scroll = log.scrollHeight-log.scrollTop-log.clientHeight < 5 ? Infinity : log.scrollTop;
    activityRefreshUnread();
    activityScheduleSeen();
  };
  $('activity-jump').onclick = () => { log.scrollTop = log.scrollHeight; activityScheduleSeen(); };
}
