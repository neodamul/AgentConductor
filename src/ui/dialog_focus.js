// A pointer-opened dialog keeps its automatic focus subtle until keyboard input.
// Keyboard and assistive-technology activation use the normal focus indicator.
(() => {
  let pointerInput = false;
  document.addEventListener('pointerdown', () => { pointerInput = true; }, true);
  document.addEventListener('keydown', () => { pointerInput = false; }, true);
  document.addEventListener('click', event => {
    if (event.isTrusted && event.detail === 0) pointerInput = false;
  }, true);

  const open = HTMLDialogElement.prototype.showModal;
  HTMLDialogElement.prototype.showModal = function () {
    open.apply(this, arguments);
    if (!pointerInput) return;
    this.classList.add('quiet-focus');
    const loud = () => {
      this.classList.remove('quiet-focus');
      this.removeEventListener('keydown', loud, true);
      this.removeEventListener('close', loud);
    };
    this.addEventListener('keydown', loud, { once: true, capture: true });
    this.addEventListener('close', loud, { once: true });
  };
})();
