// GitHub #1312: the throwaway repository and the fixture agent CLI the walkthrough works with.
const fs = require('node:fs');
const path = require('node:path');
const {execFileSync} = require('node:child_process');

const exe = name => process.platform === 'win32' ? `${name}.exe` : name;

function git(repo, ...args) { execFileSync('git', ['-C', repo, ...args], {stdio: 'ignore'}); }

// A git repository with one committed file, like the backend tests' fixture repository.
function repository(work) {
  const repo = path.join(work, 'repo');
  if (fs.existsSync(path.join(repo, '.git'))) return repo;
  fs.mkdirSync(repo, {recursive: true});
  git(repo, 'init', '-b', 'main');
  git(repo, 'config', 'user.name', 'E2E');
  git(repo, 'config', 'user.email', 'e2e@example.invalid');
  fs.writeFileSync(path.join(repo, 'base.txt'), 'base\n');
  git(repo, 'add', '.');
  git(repo, 'commit', '-m', 'base');
  return repo;
}

// The deterministic agent of the backend tests: `plan` answers as coordinator, `task` writes its owned file.
function agent(context) { return compiled(context, 'tests/support/mock_agent.rs', 'mock_agent'); }

function compiled(context, source, name) {
  const out = path.join(context.work, 'bin', exe(name));
  // Rebuilt when the source changed: checkpoints carry the fixtures of the commit that made them, and a
  // restored copy has a fresh modification time, so the source digest decides.
  const source_ = path.join(context.repoRoot, source), stamp = `${out}.sha256`;
  // The `mod x;` files beside it count too (mock_agent.rs pulls in mock_e2e.rs and others).
  const text = fs.readFileSync(source_, 'utf8'), hash = require('node:crypto').createHash('sha256').update(text);
  for (const [, mod] of text.matchAll(/^mod (\w+);/gm)) hash.update(fs.readFileSync(path.join(path.dirname(source_), `${mod}.rs`)));
  const digest = hash.digest('hex');
  if (!fs.existsSync(out) || !fs.existsSync(stamp) || fs.readFileSync(stamp, 'utf8') !== digest) {
    fs.mkdirSync(path.dirname(out), {recursive: true});
    execFileSync('rustc', [source_, '-o', out], {stdio: 'inherit'});
    fs.writeFileSync(stamp, digest);
  }
  return out;
}

// The release feed the update check reads: by default the running version, so the app is up to date.
function feed(context, release) {
  const file = path.join(context.work, 'feed.json');
  if (release || !fs.existsSync(file)) fs.writeFileSync(file, JSON.stringify(release || {tag_name: `v${context.version}`, assets: [], body: ''}));
  return file;
}

// The native pickers answer from these variables (src/ui/picker.rs), so no OS dialog opens; `curl`
// on PATH is the fixture that serves the release feed and refuses every other request; Finder,
// Explorer and browser launches are recorded in opened.txt instead (src/subprocess.rs).
// `quota-once` mock tasks hit the usage limit once, remembering it here (tests/support/mock_agent.rs).
function markers(context) {
  const dir = path.join(context.work, 'markers');
  fs.mkdirSync(dir, {recursive: true});
  return dir;
}

function environment(context) {
  const repo = repository(context.work);
  compiled(context, 'tests/support/e2e_curl.rs', 'curl');
  return {AGENTCONDUCTOR_PICK_FOLDER: context.pickFolder || repo, AGENTCONDUCTOR_PICK_EXECUTABLE: agent(context), AC_E2E_FEED: feed(context),
    AC_E2E_OPEN: compiled(context, 'tests/support/e2e_open.rs', 'e2e_open'), AC_E2E_OPENED: path.join(context.work, 'opened.txt'),
    AC_E2E_SENT: path.join(context.work, 'sent.txt'), MOCK_MARKERS: markers(context),
    // tests/support/claude_policy_agent.rs (the S4 tool step's Claude CLI) reports a refused Bash call;
    // with no live wait the worker stops at once and the request stays for a person. A step may pick
    // another mode (the S4 native-callback step runs it in `default`, a weaker mode than full access).
    AC_POLICY_MODE: context.policyMode || 'human-denied', AGENTCONDUCTOR_TOOL_DECISION_WAIT_SECS: '0',
    PATH: path.join(context.work, 'bin') + path.delimiter + process.env.PATH};
}

// The start-job record a crash leaves (D5): terminal, but without the exit identity the broker writes
// after waiting, as tests/update_cli_contract/retained.rs. Written fresh, since records older than the
// boot are taken as quiescent.
function retainedJob(context) {
  const process_ = path.join(context.work, 'home/.agentconductor/desktop/coordinator-ui-e2e-retained/process');
  fs.rmSync(path.dirname(process_), {recursive: true, force: true});
  fs.mkdirSync(process_, {recursive: true});
  fs.writeFileSync(path.join(process_, 'owner.json'), JSON.stringify({coordinator_pid: process.pid, pid: null, process_group: null,
    phase: 'terminal', exit_code: null, termination_signal: null, stopped: false, timed_out: false}));
  return process_;
}

// Messenger deliveries the fixture curl accepted, as `"url" body` lines.
function sent(context) {
  const file = path.join(context.work, 'sent.txt');
  return fs.existsSync(file) ? fs.readFileSync(file, 'utf8').trim().split('\n').filter(Boolean) : [];
}

// What the app asked the system to open (a URL, or `-R path` to reveal a file), oldest first.
function opened(context) {
  const file = path.join(context.work, 'opened.txt');
  return fs.existsSync(file) ? fs.readFileSync(file, 'utf8').trim().split('\n').filter(Boolean) : [];
}

module.exports = {repository, agent, compiled, environment, feed, git, opened, retainedJob, sent};
