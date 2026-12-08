// GitHub #1227: the next-Phase popup follows the plan order, never the Phase that just finished.
const assert = require('assert');
const fs = require('fs');
const src = fs.readFileSync(require('path').join(__dirname, '../src/ui/startup.js'), 'utf8');
const body = src.match(/function followingPhase\(goal,proposal\)\{[\s\S]*?\n?return phases\[at\+1\]\?\.id\|\|null;\}/);
assert(body, 'followingPhase is defined in startup.js');
const followingPhase = new Function(`${body[0]};return followingPhase;`)();
const goal = {plan:{phases:[{id:'01'},{id:'02'},{id:'03'}]},progress:{current_phase:'01'}};
assert.strictEqual(followingPhase(goal,{slug_phase:'02',phase:'ready'}),'02');
assert.strictEqual(followingPhase(goal,{slug_phase:'01',phase:'starting'}),'02');
assert.strictEqual(followingPhase(goal,{slug_phase:'03',phase:'starting'}),null);
assert.strictEqual(followingPhase(goal,null),'01');
assert.strictEqual(followingPhase({plan:{phases:[]},progress:{current_phase:null}},null),null);
assert.strictEqual(followingPhase({...goal,progress:{stage:'completed',current_phase:null}},{slug_phase:'03',phase:'ready'}),null);
console.log('following phase ok');
