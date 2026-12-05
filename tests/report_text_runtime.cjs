// GitHub #1188: a coordinator report stored as a raw provider error event shows the event's message.
const fs = require('node:fs'), vm = require('node:vm'), assert = require('node:assert/strict');
const source = fs.readFileSync('src/ui/room_timeline.js', 'utf8');
const start = source.indexOf('function activityReportText('), end = source.indexOf('\nfunction ', start + 1);
assert.ok(start >= 0 && end > start);
const context = vm.createContext({});
vm.runInContext(source.slice(start, end) + '\nthis.f = activityReportText;', context);
const text = context.f;
const raw = '{"error":{"message":"ECONNREFUSED: Unable to connect. Is the computer able to access the url?","type":"provider.transport"},"sessionID":"ses_x","timestamp":1,"type":"error"}';
assert.equal(text(raw), 'ECONNREFUSED: Unable to connect. Is the computer able to access the url?');
assert.equal(text('{"message":"quota exhausted"}'), 'quota exhausted');
assert.equal(text('Tests failed: 2 of 9'), 'Tests failed: 2 of 9');
assert.equal(text('{not json'), '{not json');
assert.equal(text('{"type":"error"}'), '{"type":"error"}');
assert.ok(fs.readFileSync('src/ui/room_recovery.js', 'utf8').includes("activityReportText(String(failure))"), 'the last-error notice shows the message too');
console.log('Coordinator reports show a provider error message instead of its raw event.');
