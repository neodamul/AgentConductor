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
  if (!fs.existsSync(out)) {
    fs.mkdirSync(path.dirname(out), {recursive: true});
    execFileSync('rustc', [path.join(context.repoRoot, source), '-o', out], {stdio: 'inherit'});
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
// on PATH is the fixture that serves the release feed and refuses every other request.
function environment(context) {
  const repo = repository(context.work);
  compiled(context, 'tests/support/e2e_curl.rs', 'curl');
  return {AGENTCONDUCTOR_PICK_FOLDER: repo, AGENTCONDUCTOR_PICK_EXECUTABLE: agent(context), AC_E2E_FEED: feed(context),
    PATH: path.join(context.work, 'bin') + path.delimiter + process.env.PATH};
}

module.exports = {repository, agent, environment, feed, git};
