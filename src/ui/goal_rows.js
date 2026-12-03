// GitHub #402 / DD-222: row actions of the Goal list — Result (the same centered popup as a completed run), the Goal
// folder in Finder/Explorer and the permanent deletion behind a centered confirmation (Cancel is the default).
// The requests are the startup requests goal_result, goal_folder and delete_goal; nothing is removed optimistically.
window.acGoalRows = (() => {
  const $ = id => document.getElementById(id);
  const SVG = 'http://www.w3.org/2000/svg';
  const FOLDER = 'M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z';
  const TRASH = 'M4 7h16M10 11v6M14 11v6M6 7l1 12a2 2 0 0 0 2 2h6a2 2 0 0 0 2-2l1-12M9 7V4h6v3';
  function icon(path) {
    const svg = document.createElementNS(SVG, 'svg');
    for (const [k, v] of Object.entries({ viewBox: '0 0 24 24', width: 18, height: 18, fill: 'none', stroke: 'currentColor', 'stroke-width': 1.6, 'stroke-linecap': 'round', 'stroke-linejoin': 'round', 'aria-hidden': 'true' })) svg.setAttribute(k, v);
    const p = document.createElementNS(SVG, 'path'); p.setAttribute('d', path); svg.append(p); return svg;
  }
  function iconButton(cls, path, labelKey, slug, onclick) {
    const b = document.createElement('button'); b.type = 'button'; b.className = cls; b.append(icon(path));
    AC_I18N.bind(b, () => acMessage(labelKey, { value1: slug }), 'title'); AC_I18N.bind(b, () => acMessage(labelKey, { value1: slug }), 'aria-label');
    b.onclick = onclick; return b;
  }
  // Retries the same reviewed Goal and folder with a fresh revision while owned work drains; errors propagate.
  async function confirmDelete(request, fresh, target, { delay = 1000, tries = 60, sleep = ms => new Promise(r => setTimeout(r, ms)), onPending } = {}) {
    for (let i = 0; i < tries; i++) {
      const r = await request({ kind: 'delete_goal', revision: fresh(), slug: target.slug, goal: target.goal, root: target.root });
      if (r.deleted) return { deleted: true, changed: r.changed };
      onPending?.(i); await sleep(delay);
    }
    return { deleted: false, timedOut: true };
  }
  function review(ctx, s) {
    const dialog = $('start-delete-goal'), status = $('start-delete-goal-status'), confirm = $('start-delete-goal-confirm');
    ctx.request({ kind: 'goal_folder', slug: s.slug, open: false }).then(folder => {
      $('start-delete-goal-name').textContent = folder.goal; $('start-delete-goal-path').textContent = folder.root;
      status.textContent = ''; status.hidden = true; confirm.disabled = false; dialog.returnValue = '';
      confirm.onclick = async () => {
        confirm.disabled = true; status.hidden = false;
        try {
          const done = await confirmDelete(ctx.request, ctx.revision, { slug: folder.slug, goal: folder.goal, root: folder.root }, { onPending: () => AC_I18N.bind(status, () => acMessage('startup.delete_goal_pending')) });
          if (done.deleted) { dialog.close(); ctx.notice(() => acMessage('startup.delete_goal_done', { value1: s.slug })); await ctx.poll(); }
          else { status.textContent = acMessage('startup.delete_goal_timeout'); confirm.disabled = false; }
        } catch (e) { status.textContent = e.message; confirm.disabled = false; }
      };
      dialog.showModal();
    }).catch(e => ctx.notice(e.message, true));
  }
  async function showResult(ctx, s) {
    const r = await ctx.request({ kind: 'goal_result', slug: s.slug });
    if (!r.report) { ctx.notice(() => acMessage('startup.goal_row_no_result'), true); return; }
    const phaseResults = r.phase_results?.length > 1 ? r.phase_results : null;
    acResultView.show({ summary: r.report.latest_review?.summary, goal: r.goal || r.report.plan?.goal || s.slug, branch: r.report.branch, repo: r.report.repo, commit: r.evidence?.report?.candidate?.commit, diff: r.evidence?.diff, tests: r.evidence?.test_output, details: r.details, phaseResults });
  }
  // One line only when the slug fits beside the date, tag and toggle; re-checked on the next frame after a row's width
  // changes, so the layout switch never runs inside the observer callback (no ResizeObserver loop error).
  // GitHub #1152: inspected and expanded rows survive the list re-rendering on each refresh.
  let inspected = null; const opened = new Set(), expandable = new WeakMap();
  function fit(head) {
    const slug = head.querySelector('strong'); if (!slug || !head.clientWidth) return;
    expandable.get(head)?.();
    head.classList.add('one-line');
    if (slug.scrollWidth > slug.clientWidth + 1) head.classList.remove('one-line');
  }
  const widths = new WeakMap();
  const observer = typeof ResizeObserver === 'function' ? new ResizeObserver(entries => { for (const e of entries) { const w = Math.round(e.contentRect.width); if (widths.get(e.target) !== w) { widths.set(e.target, w); requestAnimationFrame(() => fit(e.target)); } } }) : null;
  // item: the row built by startup.js; ctx: { request, revision, poll, notice, busy, actions: [existing row buttons] }.
  function decorate(item, s, ctx) {
    const info = document.createElement('div'); info.className = 'goal-row-info'; info.append(...item.childNodes);
    // GitHub #1125: slug and date left, status tag and Expand/Collapse right; a 2x2 grid when the slug does not fit one line.
    const head = info.firstElementChild; head.classList.add('goal-row-head');
    // GitHub #753/#1152: the goal text keeps its line breaks and shows two lines; an inactive Goal's Phase list is part of
    // the expandable content. The toggle is enabled only when there is something to expand.
    const text = info.querySelector('.small.muted'), phases = !s.active ? info.querySelector('.goal-phases') : null;
    const toggle = document.createElement('button'); toggle.type = 'button'; toggle.className = 'goal-row-toggle';
    const label = () => acMessage(toggle.getAttribute('aria-expanded') === 'true' ? 'startup.goal_row_collapse' : 'startup.goal_row_expand');
    const setOpen = open => {
      toggle.setAttribute('aria-expanded', String(open)); text?.classList.toggle('open', open); if (phases) phases.hidden = !open;
      if (open) opened.add(s.slug); else opened.delete(s.slug); AC_I18N.bind(toggle, label);
    };
    if (text && text.textContent.trim()) text.classList.add('goal-row-text');
    if (text?.textContent.trim() || phases) {
      setOpen(opened.has(s.slug)); toggle.onclick = () => setOpen(toggle.getAttribute('aria-expanded') !== 'true');
      head.append(toggle); // GitHub #1022/#1125: in the header row, so Collapse stays where Expand was.
      expandable.set(head, () => {
        const open = text?.classList.contains('open'); text?.classList.remove('open');
        const clamped = !!text && text.scrollHeight > text.clientHeight + 1; if (open) text.classList.add('open');
        toggle.disabled = !(clamped || phases); if (toggle.disabled) setOpen(false);
        AC_I18N.bind(toggle, () => toggle.disabled ? acMessage('startup.goal_row_nothing_to_expand') : '', 'title');
      });
    }
    // GitHub #1152: a click on the row outside its buttons (or Enter/Space on the focused row) inspects the Goal: the row is
    // highlighted and expanded. Inspecting never selects or resumes the Goal; only the row's own buttons do that.
    item.dataset.slug = s.slug; item.tabIndex = 0;
    const inspect = () => {
      inspected = s.slug;
      for (const row of document.querySelectorAll('.goal-list-row')) { const on = row.dataset.slug === s.slug; row.classList.toggle('inspected', on); if (on) row.setAttribute('aria-current', 'true'); else row.removeAttribute('aria-current'); }
      if (!toggle.disabled && toggle.isConnected) setOpen(true);
    };
    if (inspected === s.slug) { item.classList.add('inspected'); item.setAttribute('aria-current', 'true'); }
    item.addEventListener('click', e => { if (!e.target.closest('button,a,input,select,textarea')) inspect(); });
    item.addEventListener('keydown', e => { if (e.target === item && (e.key === 'Enter' || e.key === ' ')) { e.preventDefault(); inspect(); } });
    if (s.references?.length) {
      const refs = document.createElement('span');
      refs.className = 'small muted goal-reference-ids';
      refs.textContent = s.references.map(r => (r.kind === 'jira' ? 'Jira' : 'Confluence') + ': ' + r.id).join(' · ');
      head.after(refs);
    }
    if (createdMs(s) !== undefined) {
      const date = new Date(s.created_ms);
      const time = document.createElement('time');
      time.className = 'small muted goal-created';
      time.dateTime = date.toISOString();
      AC_I18N.bind(time, () => date.toLocaleDateString(AC_I18N.current()));
      head.querySelector('strong').after(time);
    }
    observer?.observe(head); requestAnimationFrame(() => fit(head));
    const actions = document.createElement('div'); actions.className = 'goal-row-actions';
    const folder = iconButton('goal-folder', FOLDER, 'startup.goal_row_folder', s.slug, () => ctx.request({ kind: 'goal_folder', slug: s.slug, open: true }).catch(e => ctx.notice(e.message, true)));
    actions.append(folder);
    if (s.progress?.stage === 'completed') {
      const result = document.createElement('button'); result.type = 'button'; result.className = 'quiet small-button goal-result';
      AC_I18N.bind(result, () => acMessage('startup.goal_row_result')); result.onclick = () => showResult(ctx, s).catch(e => ctx.notice(e.message, true)); actions.append(result);
    }
    actions.append(...ctx.actions);
    const trash = iconButton('goal-trash', TRASH, 'startup.goal_row_trash', s.slug, () => review(ctx, s));
    trash.disabled = ctx.busy(); folder.disabled = ctx.busy();
    item.classList.add('goal-list-row'); item.replaceChildren(trash, head, info, actions); // #1125: the header spans the row up to its right edge
  }
  const pageSize = 10;
  const collator = new Intl.Collator('en', { numeric: true, sensitivity: 'base' });
  function createdMs(row) {
    const ms = row.created_ms;
    return Number.isFinite(ms) && ms > 0 && ms <= 8.64e15 ? ms : undefined;
  }
  function listPage(entries, query, sort = 'created-desc', page = 1) {
    const terms = query.trim().toLowerCase().replace(/:\s+/g, ':').split(/\s+/).filter(Boolean);
    const rows = entries.filter(row => {
      if (!terms.length) return true;
      const fields = [row.goal, row.slug, ...(row.references || []).map(r => r.kind + ':' + r.id)];
      return terms.every(term => fields.some(field => field.toLowerCase().includes(term)));
    });
    const [kind, order] = sort.split('-');
    const direction = order === 'desc' ? -1 : 1;
    const compare = kind === 'created'
      ? (a, b) => direction * (a - b)
      : (a, b) => direction * collator.compare(a, b);
    const keys = new Map(rows.map(row => [
      row, kind === 'created' ? createdMs(row)
        : (row.references || []).filter(ref => ref.kind === kind).map(ref => ref.id).sort(compare)[0]
    ]));
    rows.sort((a, b) => {
      const left = keys.get(a), right = keys.get(b);
      if (left === undefined || right === undefined) return Number(left === undefined) - Number(right === undefined);
      return compare(left, right);
    });
    const pages = Math.max(1, Math.ceil(rows.length / pageSize));
    page = Math.max(1, Math.min(page, pages));
    return { rows: rows.slice((page - 1) * pageSize, page * pageSize), page, pages, total: rows.length };
  }
  let historyPage = 1;
  function resetList() {
    $('start-goal-search').value = '';
    $('start-goal-sort').value = 'created-desc';
    historyPage = 1;
  }
  function renderList(entries, row, empty) {
    const search = $('start-goal-search'), sort = $('start-goal-sort');
    const prev = $('start-goal-prev'), next = $('start-goal-next');
    function update() {
      const view = listPage(entries, search.value, sort.value, historyPage);
      historyPage = view.page;
      const children = view.rows.map(goal => {
        const item = row(goal);
        item.setAttribute('role', 'listitem');
        return item;
      });
      if (!view.total) {
        const msg = entries.length ? document.createElement('p') : empty();
        msg.setAttribute('role', 'listitem');
        if (entries.length) {
          msg.className = 'small muted';
          AC_I18N.bind(msg, () => acMessage('startup.goal_search_empty'));
        }
        children.push(msg);
      }
      AC_I18N.replace($('start-goal-list'), ...children);
      $('start-goal-pagination').hidden = view.pages <= 1;
      prev.disabled = view.page <= 1;
      next.disabled = view.page >= view.pages;
      AC_I18N.bind($('start-goal-page'), () => acMessage('startup.goal_page_count', view));
    }
    search.oninput = sort.onchange = () => { historyPage = 1; update(); };
    prev.onclick = () => { historyPage--; update(); };
    next.onclick = () => { historyPage++; update(); };
    update();
  }
  return { confirmDelete, decorate, listPage, renderList, resetList };
})();
