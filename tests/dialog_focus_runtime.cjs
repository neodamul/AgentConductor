const assert = require('node:assert/strict');
const fs = require('node:fs');
const vm = require('node:vm');

const document = new EventTarget();
class Dialog extends EventTarget {
  classList = new Set();
  constructor() {
    super();
    this.classList.remove = this.classList.delete;
  }
  showModal() {}
  close() { this.dispatchEvent(new Event('close')); }
}

vm.runInNewContext(fs.readFileSync('src/ui/dialog_focus.js', 'utf8'), {
  HTMLDialogElement: Dialog,
  document,
});

const dialog = new Dialog();
const quiet = () => dialog.classList.has('quiet-focus');
const input = type => document.dispatchEvent(new Event(type));

input('keydown');
dialog.showModal();
assert.equal(quiet(), false, 'keyboard opens with normal focus styling');
dialog.close();

input('pointerdown');
dialog.showModal();
assert.equal(quiet(), true, 'pointer open keeps the first ring quiet');
dialog.dispatchEvent(new Event('keydown'));
assert.equal(quiet(), false, 'switching to the keyboard restores the ring');
dialog.close();

input('pointerdown');
dialog.showModal();
dialog.close();
assert.equal(quiet(), false, 'closing removes pointer styling');
input('keydown');
dialog.showModal();
assert.equal(quiet(), false, 'keyboard reopening is independent of the previous pointer open');
