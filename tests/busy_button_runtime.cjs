// User request 2026-10-14: a pressed button shows its work is running, distinct from disabled.
const vm = require('node:vm'), fs = require('node:fs'), assert = require('node:assert/strict');
const source = fs.readFileSync('src/ui/i18n.js', 'utf8');
const press = source.slice(source.indexOf('const AC_PRESS='));
let clickHandler = null;
const document = { addEventListener(kind, handler) { if (kind === 'click') clickHandler = handler; } };
function button(visible = true, dialog = null) {
  const classes = new Set(), attrs = {};
  return {
    dataset: {}, closest(selector) { return selector === 'dialog' ? dialog : this; },
    getClientRects() { return (typeof visible === 'function' ? visible() : visible) ? [{}] : []; },
    show(on) { visible = on; },
    classList: { toggle(c, on) { on ? classes.add(c) : classes.delete(c); }, contains: c => classes.has(c) },
    setAttribute(k, v) { attrs[k] = v; }, removeAttribute(k) { delete attrs[k]; }, attrs,
  };
}
const AC_PRESS = vm.runInNewContext(press + ';AC_PRESS', { document, Date, Promise });
(async () => {
  const save = button();
  clickHandler({ target: save });
  let finish;
  const pending = AC_PRESS.track(new Promise(resolve => { finish = resolve; }));
  assert.ok(save.classList.contains('is-busy'), 'marked while the request runs');
  assert.equal(save.attrs['aria-busy'], 'true');
  finish('done');
  assert.equal(await pending, 'done');
  assert.ok(!save.classList.contains('is-busy'), 'cleared when the request ends');

  const run = button();
  clickHandler({ target: run });
  AC_PRESS.hold(run, true);
  await AC_PRESS.track(Promise.resolve());
  assert.ok(run.classList.contains('is-busy'), 'held while its background job runs');
  AC_PRESS.hold(run, false);
  assert.ok(!run.classList.contains('is-busy'), 'released when the job ends');

  // GitHub #856: Next clicks the hidden prepare button; the bar stays on Next.
  const next = button(), prepare = button(false);
  clickHandler({ target: next }); clickHandler({ target: prepare });
  let done;
  const plan = AC_PRESS.track(new Promise(resolve => { done = resolve; }));
  assert.ok(next.classList.contains('is-busy') && !prepare.classList.contains('is-busy'), 'the visible pressed button carries the bar');
  AC_PRESS.hold(next, false);
  assert.ok(next.classList.contains('is-busy'), 'releasing a hold never clears a running request mark');
  done(); await plan;
  assert.ok(!next.classList.contains('is-busy'), 'cleared when that request ends');
  const regenerate = button(); clickHandler({ target: regenerate });
  let slow; const first = AC_PRESS.track(new Promise(resolve => { slow = resolve; }));
  await AC_PRESS.track(Promise.resolve());
  assert.ok(regenerate.classList.contains('is-busy'), 'a quick request does not end the bar while another from the same press runs');
  slow(); await first;
  assert.ok(!regenerate.classList.contains('is-busy'), 'the bar ends with the last request');

  // GitHub #1112: Report bug… opens a dialog; its zip button closes the dialog before the request runs.
  const report = button(), dialog = {}, zip = button(true, dialog);
  clickHandler({ target: report }); dialog.acOpener = report; clickHandler({ target: zip });
  zip.show(false);
  let zipped; const bug = AC_PRESS.track(new Promise(resolve => { zipped = resolve; }));
  assert.ok(report.classList.contains('is-busy') && !zip.classList.contains('is-busy'), 'the dialog opener carries the bar once the dialog closes');
  zipped(); await bug;
  assert.ok(!report.classList.contains('is-busy'), 'cleared when the dialog request ends');
  // A native menu opened the dialog: no page button is marked, the status line names the wait instead.
  const menuDialog = { acOpener: null }, menuZip = button(true, menuDialog);
  clickHandler({ target: menuZip }); menuZip.show(false);
  await AC_PRESS.track(Promise.resolve());
  assert.ok(!report.classList.contains('is-busy') && !menuZip.classList.contains('is-busy'), 'no stale button is marked');
  console.log('Busy buttons: request mark, background hold, release, hidden-proxy and dialog-opener press passed');
})().catch(error => { console.error(error); process.exit(1); });
