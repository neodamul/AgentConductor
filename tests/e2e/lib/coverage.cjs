// GitHub #1312 (plan 4.1): a kind that coverage.json assigns to a step must really be sent in that
// step; kinds still planned for a later phase are counted, not hidden.
const fs = require('node:fs');

function check(kinds, file) {
  const listed = JSON.parse(fs.readFileSync(file, 'utf8')).kinds;
  const problems = [];
  for (const [kind, entry] of Object.entries(listed)) {
    if (entry.step && kinds[entry.step] && !kinds[entry.step].includes(kind)) problems.push(`step ${entry.step} did not send ${kind}`);
  }
  const all = Object.values(listed);
  const count = key => all.filter(entry => entry[key]).length;
  return {problems, summary: `${count('step')} kinds covered by a step, ${count('exempt')} exempt, ${count('planned')} planned of ${all.length}`};
}

module.exports = {check};
