#!/usr/bin/env node
// GitHub #1312: the release UI walkthrough. Drives the real UI against the real backend through the
// e2e harness, step by step, saving a checkpoint after each passing step.
//   cargo build --features e2e
//   node tests/e2e/run.cjs [--from STEP] [--to STEP] [--list] [--fresh] [--keep] [--live [MODEL]] [--name NAME]
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {findChrome, launch} = require('../design_parity/cdp.cjs');
const harness = require('./lib/harness.cjs');
const checkpoints = require('./lib/checkpoint.cjs');
const reports = require('./lib/report.cjs');
const {page} = require('./lib/page.cjs');
const {steps} = require('./steps.cjs');

// D2: the live lane uses OpenCode with a free model unless another model is named.
const LIVE_MODEL = 'opencode/deepseek-v4.1-flash-free';

function options(argv) {
  const o = {name: 'default', live: null};
  for (let i = 0; i < argv.length; i++) {
    const a = argv[i], next = () => argv[++i];
    if (a === '--from') o.from = next();
    else if (a === '--to') o.to = next();
    else if (a === '--list') o.list = true;
    else if (a === '--fresh') o.fresh = true;
    else if (a === '--keep') o.keep = true;
    else if (a === '--name') o.name = next();
    else if (a === '--live') o.live = argv[i + 1] && !argv[i + 1].startsWith('--') ? next() : LIVE_MODEL;
    else throw Error(`unknown option ${a}`);
  }
  return o;
}

const repoRoot = path.resolve(__dirname, '../..');
const version = () => {
  const cargo = /^version = "([^"]+)"/m.exec(fs.readFileSync(path.join(repoRoot, 'Cargo.toml'), 'utf8'))[1];
  const hotfix = fs.readFileSync(path.join(repoRoot, 'hotfix.txt'), 'utf8').trim();
  return `${cargo}.${hotfix || 0}`;
};

// Request kinds the harness logged, in order (`e2e-kind <kind>` lines of harness.log).
const sentKinds = work => {
  const log = path.join(work, 'harness.log');
  return fs.existsSync(log) ? [...fs.readFileSync(log, 'utf8').matchAll(/^e2e-kind (\S+)$/gm)].map(m => m[1]) : [];
};

async function main() {
  const o = options(process.argv.slice(2));
  // The live lane walks Goal 1 only: the later steps rely on the fixture agents' exact output.
  if (o.live) { steps.splice(steps.findIndex(s => s.name === 'goal1-review') + 1); if (o.name === 'default') o.name = 'live'; }
  const names = steps.map(s => s.name);
  const index = name => { const i = names.indexOf(name); if (i < 0) throw Error(`unknown step ${name}; steps: ${names.join(', ')}`); return i; };
  const base = path.join(repoRoot, 'target/e2e-run', o.name);
  const store = checkpoints.create(base);
  if (o.list) {
    for (const s of steps) console.log(`${s.name.padEnd(14)} ${store.has(s.name) ? `checkpoint ${store.info(s.name).commit}` : '-'}  ${s.title}`);
    return;
  }
  if (o.fresh) store.forget();
  const from = o.from ? index(o.from) : 0, to = o.to ? index(o.to) : steps.length - 1;
  let first = from, resumed = null;
  if (from > 0 && store.has(names[from - 1])) {
    const info = store.restore(names[from - 1]);
    resumed = `${names[from - 1]} (${info.commit})`;
  } else {
    store.fresh();
    first = 0;
  }
  const binary = process.env.AC_E2E_BIN || path.join(repoRoot, 'target/debug', process.platform === 'win32' ? 'agentconductor.exe' : 'agentconductor');
  // A plain cargo build or test replaces the binary with one without the harness, so build it each time
  // (cargo does nothing when it is current).
  if (!process.env.AC_E2E_BIN) require('node:child_process').execFileSync('cargo', ['build', '-q', '--features', 'e2e'], {cwd: repoRoot, stdio: 'inherit'});
  if (!fs.existsSync(binary)) throw Error(`missing ${binary}; run: cargo build --features e2e`);
  const report = reports.create(path.join(repoRoot, 'target/e2e-report', `${version()}-${process.platform}`),
    {version: version(), os: `${process.platform} ${os.release()}`, commit: store.commit(), agents: o.live ? `live ${o.live}` : 'fixture', resumed});
  if (resumed && resumed.split('(')[1] !== `${store.commit()})`) console.log(`note: resuming from a checkpoint made on another commit: ${resumed}`);
  const chrome = findChrome();
  if (!chrome) throw Error('Chrome not found; install Google Chrome or set CHROME to a Chromium browser such as Edge');
  const browser = await launch(chrome, {width: 1440, height: 960, scale: 1});
  const context = {work: store.work, repoRoot, live: o.live, binary, version: version(), data: {}};
  let server = null, failed = null;
  const kinds = {};
  const open = async () => {
    server = await harness.start(binary, store.work, require('./fixtures.cjs').environment(context));
    await browser.goto(server.url);
    context.page = page(browser);
    context.state = server.state;
    await context.page.until(`q('start-name')`, 'Workspace page loaded', 30000);
  };
  const close = async () => { if (server) { await server.stop(); server = null; } };
  try {
    for (let i = first; i <= to; i++) {
      const step = steps[i], prerequisite = i < from;
      const seen = sentKinds(store.work).length;
      // A step may set what the harness starts with (for example the folder the picker answers).
      step.before?.(context);
      await open();
      await report.step(prerequisite ? `${step.name} (prerequisite)` : step.name, async () => {
        const note = await step.run(context);
        const errors = await context.page.errors();
        if (errors.length) throw Error(`page errors: ${errors.join(' | ')}`);
        return note;
      }, () => browser.shot());
      await close();
      kinds[step.name] = sentKinds(store.work).slice(seen);
      store.save(step.name);
      console.log(`passed ${step.name}`);
    }
  } catch (error) {
    failed = error;
    console.error(`failed: ${error.message}`);
  } finally {
    await close();
    await browser.close();
  }
  const coverage = require('./lib/coverage.cjs').check(kinds, path.join(__dirname, 'coverage.json'));
  if (!failed && !o.live && coverage.problems.length) failed = Error(coverage.problems.join('; '));
  const result = report.finish(failed ? 'failed' : 'passed', {coverage: coverage.summary, kinds});
  console.log(`coverage: ${coverage.summary}`);
  console.log(`${result.result}: ${result.steps.filter(s => s.status === 'passed').length}/${result.steps.length} steps · report ${path.join(report.dir, 'report.html')}`);
  if (failed) {
    if (result.steps.length) console.log(`resume after a fix: node tests/e2e/run.cjs --from ${result.steps.at(-1).step.replace(' (prerequisite)', '')}`);
    process.exitCode = 1;
  }
  if (!o.keep && !failed) fs.rmSync(store.work, {recursive: true, force: true});
}

main().catch(error => { console.error(error); process.exitCode = 1; });
