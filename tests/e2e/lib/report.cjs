// GitHub #1312: report.json and report.html for one run, with a screenshot per step and at failures.
const fs = require('node:fs');
const path = require('node:path');

function create(dir, meta) {
  fs.rmSync(dir, {recursive: true, force: true});
  fs.mkdirSync(path.join(dir, 'shots'), {recursive: true});
  const report = {...meta, started_ms: Date.now(), steps: []};
  const escape = text => String(text).replace(/[&<>"]/g, c => ({'&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;'}[c]));
  const write = () => {
    fs.writeFileSync(path.join(dir, 'report.json'), JSON.stringify(report, null, 2));
    const rows = report.steps.map(s => `<tr class="${s.status}"><td>${escape(s.step)}</td><td>${s.status}</td>` +
      `<td>${(s.duration_ms / 1000).toFixed(1)} s</td><td>${escape(s.error || s.note || '')}</td>` +
      `<td>${s.shot ? `<a href="shots/${s.shot}"><img src="shots/${s.shot}" width="240"></a>` : ''}</td></tr>`).join('');
    fs.writeFileSync(path.join(dir, 'report.html'), `<!doctype html><meta charset="utf-8"><title>AgentConductor e2e ${escape(report.version)}</title>
<style>body{font:14px system-ui;margin:24px}table{border-collapse:collapse}td,th{border:1px solid #ccc;padding:6px 8px;vertical-align:top}
tr.passed td:nth-child(2){color:#17803d}tr.failed td:nth-child(2){color:#b42318;font-weight:700}tr.skipped td:nth-child(2){color:#777}</style>
<h1>AgentConductor e2e — ${escape(report.version)} (${escape(report.os)})</h1>
<p>Commit ${escape(report.commit)} · agents: ${escape(report.agents)} · ${report.resumed ? 'resumed from ' + escape(report.resumed) : 'from the start'}${report.result ? ' · result: <b>' + report.result + '</b>' : ''}</p>
<table><tr><th>Step</th><th>Status</th><th>Time</th><th>Detail</th><th>Screen</th></tr>${rows}</table>`);
  };
  return {
    dir,
    async step(name, fn, shoot) {
      const entry = {step: name, status: 'running', started_ms: Date.now()};
      report.steps.push(entry);
      try {
        entry.note = await fn();
        entry.status = 'passed';
      } catch (error) {
        entry.status = 'failed';
        entry.error = error.message;
        throw error;
      } finally {
        entry.duration_ms = Date.now() - entry.started_ms;
        try {
          const png = await shoot();
          if (png) { entry.shot = `${report.steps.length}-${name}.png`; fs.writeFileSync(path.join(dir, 'shots', entry.shot), png); }
        } catch {}
        write();
      }
    },
    skip(name, note) { report.steps.push({step: name, status: 'skipped', note, duration_ms: 0}); write(); },
    finish(result, extra = {}) { Object.assign(report, extra, {result, finished_ms: Date.now()}); write(); return report; },
    data: report,
  };
}

module.exports = {create};
