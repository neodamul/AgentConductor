// GitHub #1189: a retry on a refused or unresolved connection carries the "start the server or switch" hint; others do not.
const fs = require('node:fs'), vm = require('node:vm'), assert = require('node:assert/strict');
const line = fs.readFileSync('src/ui/room_activity.js', 'utf8').split('\n').find(l => l.startsWith('const providerUnreachable='));
assert.ok(line);
const context = vm.createContext({});
vm.runInContext(line + '\nthis.f = providerUnreachable;', context);
const f = context.f;
assert.equal(f({type:'provider.transport', message:'ECONNREFUSED: Unable to connect. Is the computer able to access the url?'}), true);
assert.equal(f({message:'getaddrinfo ENOTFOUND api.example.test'}), true);
assert.equal(f({type:'provider.rate_limit', message:'429 Too Many Requests'}), false);
assert.equal(f(undefined), false);
assert.ok(fs.readFileSync('src/ui/room_render.js', 'utf8').includes("providerUnreachable(raw.error)?'\\n'+acMessage('room.provider_unreachable')"));
for (const lang of ['en', 'ko']) assert.ok(require(`../src/ui/messages/${lang}.json`)['room.provider_unreachable'], lang);
console.log('Unreachable-provider retries name the fix; other retries stay plain.');
