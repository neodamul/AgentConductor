// A failed settings save stays editable; credential fields are cleared when the dialog closes.
function lockSettingsForm(dialog) {
  const controls = [...dialog.querySelectorAll('input,select,textarea,button')];
  const states = controls.map(control => control.disabled);
  controls.forEach(control => { control.disabled = true; });
  return () => controls.forEach((control, index) => { control.disabled = states[index]; });
}

function renderSettingsFailure(node, failure) {
  node.hidden = !failure;
  if (failure) AC_I18N.bind(node, () => [acMessage('startup.settings_not_saved'),
    failure.message(), failure.reenter ? acMessage('startup.messenger_reenter_credentials') : '']
    .filter(Boolean).join(' '));
}

function messengerDialog({q, el, request, notice, epoch, canSave, revision, refresh}) {
  const field = name => q('messenger-' + name);
  const dialog = q('messenger'), form = dialog.querySelector('form');
  const secretFields = {url: 'url', token: 'token', relay_url: 'relay', relay_secret: 'relay-secret'};
  const events = {
    plan_ready: 'startup.plan_ready',
    waiting_approval: 'startup.candidate_ready_for_review',
    waiting_tool_approval: 'startup.tool_request_needs_a_decision',
    waiting_availability: 'startup.waiting_for_account_availability',
    completed: 'startup.run_completed',
    failed: 'startup.run_failed',
    stopped: 'startup.run_stopped',
    blocked: 'startup.run_blocked',
  };
  let saving = false, testing = false, opening = false, failure = null, savedRevision;
  const isWebhook = () => field('kind').value === 'webhook';
  const list = name => field(name).value.split(',').map(value => value.trim()).filter(Boolean);
  function syncKind() {
    const webhook = isWebhook();
    field('template-row').hidden = field('relay-row').hidden = !webhook;
    field('slack-row').hidden = field('slack-guide').hidden = webhook;
  }
  function settings() {
    return {
      enabled: field('enabled').checked, kind: field('kind').value,
      events: [...field('events').querySelectorAll('input:checked')].map(box => box.value),
      template: isWebhook() ? field('template').value : null,
      include_goal: field('goal').checked, decisions: field('decisions').checked,
      slack_channel: field('channel').value.trim() || null,
      approvers: list('approvers'), conversation: field('conversation').checked, talkers: list('talkers'),
    };
  }
  function fill(s) {
    field('enabled').checked = s.enabled;
    field('kind').value = s.kind;
    AC_I18N.replace(field('events'), el('legend', () => acMessage('startup.notify_when')),
      ...Object.entries(events).map(([id, label]) => {
        const row = el('label', undefined, 'check-row'), box = el('input');
        box.type = 'checkbox';
        box.value = id;
        box.checked = s.events.includes(id);
        row.append(box, el('span', () => acMessage(label)));
        return row;
      }));
    field('template').value = s.template || '{"text":"{{text}}"}';
    field('goal').checked = s.include_goal;
    field('decisions').checked = s.decisions;
    field('channel').value = s.slack_channel || '';
    field('approvers').value = (s.approvers || []).join(', ');
    field('conversation').checked = !!s.conversation;
    field('talkers').value = (s.talkers || []).join(', ');
  }
  const clearSecrets = () => {
    for (const name of Object.values(secretFields)) field(name).value = '';
  };
  field('kind').onchange = syncKind;
  dialog.addEventListener('cancel', event => { if (saving) event.preventDefault(); });
  dialog.addEventListener('close', () => {
    if (!dialog.open) clearSecrets();
  });
  field('test').onclick = async () => {
    if (testing || saving) return;
    testing = field('test').disabled = true;
    if (!failure) field('error').hidden = true;
    field('result').hidden = false;
    AC_I18N.bind(field('result'), () => acMessage('startup.sending_test_message'));
    try {
      await request({kind:'test_messenger', settings:settings(), url:field('url').value.trim() || null});
      AC_I18N.bind(field('result'), () => acMessage('startup.test_message_sent'));
    } catch (error) {
      field('result').hidden = true;
      notice(error.message, true);
    } finally {
      testing = false;
      field('test').disabled = saving;
    }
  };
  form.addEventListener('submit', async event => {
    if (event.submitter?.value !== 'confirm') return;
    event.preventDefault();
    if (saving) return;
    const workspace = epoch();
    const fail = (message, reenter = false) => {
      failure = {workspace, message, reenter};
      renderSettingsFailure(field('error'), failure);
    };
    if (!canSave()) {
      fail(() => acMessage('startup.messenger_save_busy'));
      return;
    }
    saving = true;
    const unlock = lockSettingsForm(dialog);
    const secrets = Object.fromEntries(Object.entries(secretFields)
      .map(([key, name]) => [key, field(name).value.trim() || null]));
    try {
      field('error').hidden = true;
      await request({kind:'save_messenger', revision:savedRevision ?? revision(), settings:settings(), ...secrets});
      failure = null;
      await refresh();
      dialog.close('confirm');
      notice(() => acMessage('startup.messenger_settings_saved'));
    } catch (error) {
      // Refresh only the revision for retry, keeping the fields the operator sees.
      fail(() => error.message, Object.values(secrets).some(Boolean));
      try {
        const current = await request({kind:'messenger'});
        if (workspace === epoch()) savedRevision = current.revision;
      } catch {}
    } finally {
      saving = false;
      unlock();
      field('test').disabled = testing;
    }
  });
  return async function openMessenger() {
    if (opening || dialog.open) return;
    opening = true;
    const workspace = epoch();
    try {
      const current = await request({kind:'messenger'});
      if (workspace !== epoch()) return;
      if (failure?.workspace !== workspace) failure = null;
      clearSecrets();
      if (!failure) fill(current.settings);
      savedRevision = current.revision;
      AC_I18N.bind(field('url-state'), () => acMessage(current.has_url
        ? 'startup.a_webhook_url_is_saved_on_this_computer' : 'startup.no_webhook_url_is_saved_on_this_computer'));
      AC_I18N.bind(field('secret-state'), () => [
        current.has_token && acMessage('startup.slack_bot_token_saved'),
        current.has_relay && acMessage('startup.relay_url_saved'),
        current.has_relay_secret && acMessage('startup.relay_secret_saved'),
      ].filter(Boolean).join(' · '));
      syncKind();
      renderSettingsFailure(field('error'), failure);
      if (!testing) field('result').hidden = true;
      field('test').disabled = testing;
      dialog.returnValue = '';
      dialog.showModal();
    } catch (error) {
      notice(error.message, true);
    } finally {
      opening = false;
    }
  };
}

function bindAppearanceSettings({q, request, notice, epoch, loadSignal, loadUpdateSource}) {
  const dialog = q('settings'), error = q('settings-error');
  let saving = false, failure = null;
  q('settings-button').onclick = () => {
    if (failure?.workspace !== epoch()) failure = null;
    if (!failure) {
      q('language').value = AC_I18N.current();
      q('theme').value = document.documentElement.dataset.theme || 'light';
      loadSignal();
      loadUpdateSource();
    }
    renderSettingsFailure(error, failure);
    dialog.returnValue = '';
    dialog.showModal();
  };
  dialog.addEventListener('cancel', event => { if (saving) event.preventDefault(); });
  dialog.querySelector('form').addEventListener('submit', async event => {
    if (event.submitter?.value !== 'confirm') return;
    event.preventDefault();
    if (saving) return;
    saving = true;
    const workspace = epoch(), unlock = lockSettingsForm(dialog);
    error.hidden = true;
    try {
      const language = q('language').value, theme = q('theme').value;
      await request({kind:'set_language', language});
      AC_I18N.set(language);
      await request({kind:'set_theme', theme});
      document.documentElement.dataset.theme = theme;
      await request({kind:'set_signal_transport', preference:{
        transport:q('signal-transport').value, port:Number(q('signal-port').value),
      }});
      await request({kind:'set_update_settings', repository:q('update-repository').value.trim(),
        channel:q('update-channel').value, verifier_timeout:Number(q('verifier-timeout').value),
        activity_details:q('activity-details').checked});
      acActivityDetails(q('activity-details').checked);
      failure = null;
      dialog.close('confirm');
      notice(() => acMessage('startup.settings_saved'));
    } catch (problem) {
      failure = {workspace, message:() => problem.message};
      renderSettingsFailure(error, failure);
    } finally {
      saving = false;
      unlock();
    }
  });
}
