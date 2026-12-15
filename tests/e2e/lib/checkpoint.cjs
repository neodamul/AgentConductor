// GitHub #1312 (D4): the run folder is saved after each passing step, so a run can resume from any step.
const fs = require('node:fs');
const path = require('node:path');
const {execFileSync} = require('node:child_process');

function commit() {
  try { return execFileSync('git', ['rev-parse', '--short=12', 'HEAD'], {encoding: 'utf8'}).trim(); } catch { return 'unknown'; }
}

function create(base) {
  const work = path.join(base, 'work'), saved = path.join(base, 'checkpoints');
  const meta = step => path.join(saved, step, 'checkpoint.json');
  return {
    work,
    has: step => fs.existsSync(meta(step)),
    info: step => JSON.parse(fs.readFileSync(meta(step), 'utf8')),
    list: () => fs.existsSync(saved) ? fs.readdirSync(saved).filter(step => fs.existsSync(meta(step))) : [],
    // The harness is stopped first, so SQLite files and leases are closed while they are copied.
    save(step) {
      const target = path.join(saved, step);
      fs.rmSync(target, {recursive: true, force: true});
      fs.mkdirSync(target, {recursive: true});
      fs.cpSync(work, path.join(target, 'work'), {recursive: true});
      fs.writeFileSync(meta(step), JSON.stringify({step, commit: commit(), saved_ms: Date.now()}, null, 2));
    },
    // State files hold absolute paths, so a checkpoint is always restored to the same work folder.
    restore(step) {
      fs.rmSync(work, {recursive: true, force: true});
      fs.cpSync(path.join(saved, step, 'work'), work, {recursive: true});
      return this.info(step);
    },
    fresh() {
      fs.rmSync(work, {recursive: true, force: true});
      fs.mkdirSync(work, {recursive: true});
    },
    forget() { fs.rmSync(saved, {recursive: true, force: true}); },
    commit,
  };
}

module.exports = {create};
