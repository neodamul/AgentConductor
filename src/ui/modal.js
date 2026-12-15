// Use the same cancellation handlers as Escape. Keep form submission on the existing buttons.
document.addEventListener('click', event => {
  if (!(event.target instanceof Element)) return;
  const button = event.target.closest('.standard-modal .modal-close');
  if (!button) return;
  const dialog = button.closest('dialog');
  if (!dialog.open) return;
  const cancel = new Event('cancel', { cancelable: true });
  if (dialog.dispatchEvent(cancel) && dialog.open) dialog.close('cancel');
});
