// GitHub #1149: budget amounts in the agent usage popup show at most two decimals; text that is not a number stays.
const fs=require('fs'),path=require('path'),vm=require('vm'),assert=require('assert');
const ctx={window:{},document:{},AC_I18N:{current:()=>'en'},acMessage:id=>id};vm.createContext(ctx);
vm.runInContext(fs.readFileSync(path.join(__dirname,'../src/ui/quota_ring.js'),'utf8'),ctx);
const {amount}=ctx.window.acQuotaRing;
assert.strictEqual(amount('12.345678'),'12.35');
assert.strictEqual(amount('7.25'),'7.25');
assert.strictEqual(amount('50'),'50');
assert.strictEqual(amount(3.14159),'3.14');
assert.strictEqual(amount('1234.5'),'1,234.5');
assert.strictEqual(amount('n/a'),'n/a');
assert.strictEqual(amount(undefined),'-');
console.log('quota amount decimals ok');
