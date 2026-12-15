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
function agent(context) {
  const out = path.join(context.work, 'bin', exe('mock_agent'));
  if (!fs.existsSync(out)) {
    fs.mkdirSync(path.dirname(out), {recursive: true});
    execFileSync('rustc', [path.join(context.repoRoot, 'tests/support/mock_agent.rs'), '-o', out], {stdio: 'inherit'});
  }
  return out;
}

// The native pickers answer from these variables (src/ui/picker.rs), so no OS dialog opens.
function environment(context) {
  const repo = repository(context.work);
  return {AGENTCONDUCTOR_PICK_FOLDER: repo, AGENTCONDUCTOR_PICK_EXECUTABLE: agent(context)};
}

module.exports = {repository, agent, environment, git};
