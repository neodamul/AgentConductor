const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync } = require('node:child_process');
const { pathToFileURL } = require('node:url');
const { findChrome, launch } = require('./design_parity/cdp.cjs');
const dialogId = process.argv[2] || null;

(async () => {
  const chrome = findChrome();
  assert.ok(chrome, 'Chrome is required');
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'ac-standard-popup-'));
  let browser;
  try {
    const file = path.join(dir, 'app.html');
    execFileSync(process.execPath, ['tests/ui_sim/build.cjs', process.cwd(), file]);
    browser = await launch(chrome, { width: 960, height: 640 });
    await browser.goto(pathToFileURL(file).href);
    for (const [width, height] of [[960, 640], [840, 540], [640, 360]]) {
      await browser.viewport(width, height);
      const results = await browser.eval(`(() => {
        const dialogs = [...document.querySelectorAll('dialog:not(.slide-panel)')]
          .filter(dialog => ${JSON.stringify(dialogId)} === null || dialog.id === ${JSON.stringify(dialogId)});
        return dialogs.map(original => {
          const dialog = original.cloneNode(true);
          const id = dialog.id;
          original.removeAttribute('id');
          dialog.removeAttribute('open');
          document.body.append(dialog);
          try {
            dialog.showModal();
            const layout = dialog.querySelector(':scope > .modal-layout');
            const head = layout?.querySelector(':scope > .modal-header');
            const body = layout?.querySelector(':scope > .modal-body');
            const footer = layout?.querySelector(':scope > .modal-footer');
            const close = head?.querySelector('.modal-close');
            if (!head || !body || !footer || !close) return { id, missing: true };
            const row = document.createElement('div');
            row.style.height = '1200px';
            body.append(row);
            const before = [head.getBoundingClientRect().top, footer.getBoundingClientRect().bottom];
            body.scrollTop = body.scrollHeight;
            const after = [head.getBoundingClientRect().top, footer.getBoundingClientRect().bottom];
            const scroll = body.scrollTop;
            const outerScroll = dialog.scrollHeight - dialog.clientHeight;
            const buttonBox = close.getBoundingClientRect();
            const headerBox = head.getBoundingClientRect();
            const right = buttonBox.right;
            const rightInset = headerBox.right - buttonBox.right;
            const footerBox = footer.getBoundingClientRect();
            const visibleActions = [...footer.querySelectorAll('button')].filter(button => button.getClientRects().length);
            const actionsFit = visibleActions.every(button => {
              const box = button.getBoundingClientRect();
              return box.top >= footerBox.top && box.bottom <= footerBox.bottom;
            });
            const label = close.getAttribute('aria-label');
            let canceled = false;
            const prevent = event => { canceled = true; event.preventDefault(); };
            dialog.addEventListener('cancel', prevent, { once: true });
            close.click();
            const respectedCancel = dialog.open && canceled;
            close.click();
            return { id, before, after, right, rightInset, label, respectedCancel, scroll, outerScroll, actionsFit,
              submitSafe: close.type === 'button',
              closed: !dialog.open && dialog.returnValue === 'cancel',
              hasTitle: !!head.querySelector('h2'), hasActions: !!footer.querySelector('button') };
          } finally {
            dialog.close();
            dialog.remove();
            original.id = id;
          }
        });
      })()`);
      assert.equal(results.length, dialogId ? 1 : 27);
      for (const row of results) {
        const label = `${row.id} at ${width}×${height}`;
        assert.ok(!row.missing, `${label} uses the standard layout`);
        assert.ok(row.hasTitle && row.hasActions && row.label && row.submitSafe, `${label} names its controls`);
        assert.ok(row.outerScroll <= 1, `${label} outer dialog does not scroll`);
        assert.ok(row.scroll > 0, `${label} body scrolls`);
        assert.deepEqual(row.before, row.after, `${label} keeps header and footer still`);
        assert.ok(row.after[0] >= 0 && row.after[1] <= height, `${label} fits`);
        assert.ok(row.right > width / 2 && row.right <= width && row.rightInset >= 0 && row.rightInset <= 24, `${label} close button is on the right`);
        assert.ok(row.actionsFit, `${label} keeps visible actions in the footer`);
        assert.ok(row.respectedCancel && row.closed, `${label} honors cancellation`);
      }
    }
    if (dialogId) {
      console.log(`${dialogId} preserves header, footer and cancellation in three viewports.`);
      return;
    }
    const slides = await browser.eval("document.querySelectorAll('dialog.slide-panel:not(.standard-modal)').length");
    assert.equal(slides, 3);
    const mock = path.resolve('docs/design/approved-goal-ui/preview.html');
    await browser.goto(pathToFileURL(mock).href);
    const preview = await browser.eval(`[...document.querySelectorAll('dialog')].map(dialog => ({
      id: dialog.id,
      standard: dialog.classList.contains('standard-modal'),
      close: !!dialog.querySelector('.modal-header .modal-close'),
      body: !!dialog.querySelector('.modal-body'),
      actions: !!dialog.querySelector('.modal-footer button')
    }))`);
    assert.equal(preview.length, 12);
    for (const { id, standard, close, body, actions } of preview) {
      assert.ok(standard && close && body && actions, `${id} preview uses the standard layout`);
    }
    console.log('27 modals preserve header, footer and cancellation in three viewports.');
  } finally {
    if (browser) await browser.close();
    fs.rmSync(dir, { recursive: true, force: true });
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
