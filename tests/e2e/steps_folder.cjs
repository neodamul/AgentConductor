// GitHub #1317 S10: a plain-folder (non-Git) workspace — a new workspace on a folder with no
// repository runs a Goal, and its reviewed and merged changes land in the folder itself.
const fs = require('node:fs');
const path = require('node:path');
const helpers = () => require('./steps.cjs');
const {menu, named} = require('./steps_workspaces.cjs');

const FOLDER = 'E2E folder';

const steps = [
  {
    name: 'folder-workspace',
    title: 'S10: a workspace on a plain folder plans, runs, reviews and merges into the folder',
    async run(context) {
      const {dismissAbout, editAgent, plan, run, review} = helpers();
      const p = context.page;
      await dismissAbout(p);
      const folder = path.join(context.work, 'folder');
      fs.mkdirSync(folder, {recursive: true});
      fs.writeFileSync(path.join(folder, 'README.txt'), 'notes\n');
      // Agents are shared, and their edit dialog opens from the current workspace: plan at once with
      // the plain planner, and write each owned file.
      await editAgent(p, 'planner', ['plan'], ['plan', '--read-only']);
      await editAgent(p, 'mock', ['task']);
      await menu(p, 'New workspace');
      await p.until(`q('start-new-workspace').open`, 'New workspace dialog');
      await p.fill('start-new-name', FOLDER);
      await p.click('start-new-create', 'Create workspace');
      await named(p, FOLDER);
      await p.fill('start-repository', folder);
      await p.fill('start-goal', 'Write the files in a plain folder');
      await p.click('start-save', 'Save and go to step 2');
      await plan(p);
      await run(p, context);
      // A folder has no main branch; the merged files are read from the folder.
      await review(p, context, {});
      for (const file of ['one.txt', 'two.txt', 'three.txt']) {
        const content = fs.readFileSync(path.join(folder, file), 'utf8');
        if (content !== 'implemented\n') throw Error(`${file} in the folder is ${JSON.stringify(content)}`);
      }
      if (fs.existsSync(path.join(folder, '.git'))) throw Error('the folder became a Git repository');
      return 'planned, run, reviewed and merged into the plain folder';
    },
  },
];

module.exports = {steps};
