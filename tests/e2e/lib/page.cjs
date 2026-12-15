// GitHub #1312: user-level actions on the real page. Scenarios act through the DOM, never the bridge.
const helpers = String.raw`
  window.E2E = window.E2E || {
    q: id => document.getElementById(id),
    visible: el => !!el && !el.hidden && el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden',
    text: el => (el?.textContent || '').replace(/\s+/g, ' ').trim(),
    errors: [],
  };
  if (!window.E2E.hooked) {
    window.E2E.hooked = true;
    addEventListener('error', e => window.E2E.errors.push(String(e.message)));
    addEventListener('unhandledrejection', e => window.E2E.errors.push(String(e.reason?.message || e.reason)));
  }
`;

function page(browser) {
  const run = async (body, arg) => {
    const source = `(async () => { ${helpers}; const {q, visible, text} = window.E2E; const arg = ${JSON.stringify(arg ?? null)}; ${body} })()`;
    return browser.eval(source);
  };
  const api = {
    run,
    // Waits until the expression (with q, visible, text in scope) is truthy; the label names the failure.
    async until(expression, label, ms = 20000) {
      const end = Date.now() + ms;
      let last;
      while (Date.now() < end) {
        try { last = await run(`return (${expression});`); if (last) return last; } catch (error) { last = error.message; }
        await new Promise(resolve => setTimeout(resolve, 100));
      }
      throw Error(`timed out: ${label} (last: ${JSON.stringify(last)})`);
    },
    async click(id, label = id) {
      await api.until(`visible(q(${JSON.stringify(id)})) && !q(${JSON.stringify(id)}).disabled`, `${label} enabled`);
      await run(`q(arg).click(); return true;`, id);
    },
    async clickSelector(selector, label = selector) {
      await api.until(`(e => visible(e) && !e.disabled)(document.querySelector(${JSON.stringify(selector)}))`, `${label} enabled`);
      await run(`document.querySelector(arg).click(); return true;`, selector);
    },
    // Sets a field the way typing does: value, then input and change events.
    async fill(id, value) {
      await api.until(`visible(q(${JSON.stringify(id)}))`, `${id} visible`);
      await run(`const e = q(arg.id); e.focus(); e.value = arg.value; e.dispatchEvent(new Event('input', {bubbles: true})); e.dispatchEvent(new Event('change', {bubbles: true})); return true;`, {id, value});
    },
    async choose(id, value) {
      await run(`const e = q(arg.id); if (![...e.options].some(o => o.value === arg.value)) throw Error('no option ' + arg.value + ' in ' + arg.id); e.value = arg.value; e.dispatchEvent(new Event('input', {bubbles: true})); e.dispatchEvent(new Event('change', {bubbles: true})); return true;`, {id, value});
    },
    text: id => run(`return text(q(arg));`, id),
    errors: () => run(`return window.E2E.errors.splice(0);`),
    shot: () => browser.shot(),
  };
  return api;
}

module.exports = {page};
