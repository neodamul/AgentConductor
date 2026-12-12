const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {execFileSync} = require('node:child_process');
const {pathToFileURL} = require('node:url');
const {findChrome, launch} = require('./design_parity/cdp.cjs');

async function main() {
  const chrome = findChrome();
  if (!chrome) {
    if (process.env.CI) throw new Error('Chrome is required for startup accessibility checks');
    return console.log('Startup accessibility skipped: Chrome absent');
  }
  const root = path.resolve(__dirname, '..');
  const temp = fs.mkdtempSync(path.join(os.tmpdir(),'ac-startup-a11y-'));
  const page = path.join(temp,'index.html');
  let browser;
  try {
    execFileSync('node', [path.join(root,'tests/ui_sim/build.cjs'), root, page]);
    browser = await launch(chrome,{width:640,height:960,scale:1});
    await browser.goto(pathToFileURL(page).href);
    const values = await browser.eval(`(async () => {
      const q = s => document.querySelector(s), note = q('#start-save-note');
      const name = q('.startup-profile .name-row strong');
      const targets = [...document.querySelectorAll('.profile-tools :is(.remove-agent,.move-agent)')];
      const add = q('#start-add');
      const color = s => s.match(/[\u0030-9]+/g).slice(0,3).map(Number);
      const luminance = s => color(s).map(c=>c/255).map(c=>c<=.04045?c/12.92:((c+.055)/1.055)**2.4)
        .reduce((sum,c,i)=>sum+c*[.2126,.7152,.0722][i],0);
      const ratio = (a,b) => {
        const [low,high] = [luminance(a),luminance(b)].sort((x,y)=>x-y);
        return (high+.05)/(low+.05);
      };
      const contrast = () => {
        const css = getComputedStyle(add);
        return ratio(css.color,css.backgroundColor);
      };
      const light = contrast();
      document.documentElement.dataset.theme='dark';
      getComputedStyle(add).color;
      await Promise.all(add.getAnimations().map(animation => animation.finished));
      const dark = contrast();
      const refresh = document.createElement('button');
      refresh.className = 'usage-refresh refreshing';
      refresh.innerHTML = '<span class="usage-glyph">↻</span>';
      document.body.append(refresh);
      return {
        width:note.getBoundingClientRect().width, footer:note.parentElement.clientWidth,
        name:name.textContent, title:name.title, sizes:targets.map(e=>[e.offsetWidth,e.offsetHeight]),
        light, dark,
      };
    })()`);
    assert.ok(values.width >= Math.min(160,values.footer * .75), `save note squeezed to ${values.width}px in ${values.footer}px`);
    assert.ok(values.name && values.name === values.title, 'full agent name is available in a tooltip');
    assert.ok(values.sizes.length && values.sizes.every(([w,h])=>w>=24&&h>=24), JSON.stringify(values.sizes));
    for (const theme of ['light','dark']) assert.ok(values[theme]>=4.5, `${theme} Add contrast ${values[theme]}`);
    const animation = "getComputedStyle(document.querySelector('.usage-refresh.refreshing .usage-glyph')).animationName";
    await browser.reducedMotion('no-preference');
    assert.equal(await browser.eval(animation), 'quota-spin');
    await browser.reducedMotion('reduce');
    assert.equal(await browser.eval(animation), 'none', 'quota refresh respects reduced motion');
    for (const width of [640,1280]) {
      await browser.viewport(width,600);
      const profile = await browser.eval(`(()=>{
        const dialog=document.getElementById('start-agent-dialog');
        const actions=dialog.querySelector('.dialog-actions');
        const fields=dialog.querySelector('.agent-profile-fields') || dialog;
        const inside=(element,container)=>element.top>=container.top && element.bottom<=container.bottom;
        document.querySelector('.profile-tools button').click();
        const before=dialog.getBoundingClientRect();
        const initial=inside(actions.getBoundingClientRect(),before);
        const scrolls=fields.scrollHeight>fields.clientHeight;
        fields.scrollTop=fields.scrollHeight;
        const after=inside(actions.getBoundingClientRect(),dialog.getBoundingClientRect());
        dialog.close();
        return {initial,after,scrolls};
      })()`);
      assert.deepEqual(profile,{initial:true,after:true,scrolls:true},`Profile actions at ${width}×600`);
    }
    console.log(JSON.stringify(values));
  } finally {
    try { await browser?.close(); } finally { fs.rmSync(temp,{recursive:true,force:true,maxRetries:10,retryDelay:100}); }
  }
}
main().catch(error=>{console.error(error);process.exitCode=1;});
