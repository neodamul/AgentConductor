function transferDetail(transfer) {
  if (!transfer?.from || !transfer?.to) return '';
  const agents = snapshot?.report?.plan?.agents || [];
  const name = id => acAgentName(agents.find(profile => profile.id === id), agents) || id;
  let reason;
  if (transfer.trigger === 'handoff') {
    reason = acMessage('room.handoff_checkpoint_completed');
    if (transfer.handoff_summary) reason += ' · ' + transfer.handoff_summary;
  } else if (transfer.trigger === 'quota_fallback') {
    const restriction = transfer.restriction;
    const text = String(restriction?.reason || '').trim();
    if (restriction?.source === 'unreachable') {
      reason = acMessage('room.handoff_provider_unreachable');
    } else if (restriction?.source === 'quota_observation' || text === 'room.account_quota_exhausted') {
      reason = acMessage('room.account_quota_exhausted');
    } else if (/rate[ _-]?limit|too many requests|\b429\b/i.test(text)) {
      reason = acMessage('room.handoff_rate_limited');
    } else if (/unavailable|overloaded|\b503\b/i.test(text)) {
      reason = acMessage('room.handoff_service_unavailable');
    } else if (/usage[ _-]+limit|\bquota\b/i.test(text)) {
      reason = acMessage('room.account_quota_exhausted');
    } else {
      reason = text || acMessage('room.handoff_account_restricted');
    }
    if (Number.isFinite(restriction?.available_at)) {
      const at = new Date(restriction.available_at * 1000);
      if (!Number.isNaN(at.getTime())) {
        const options = at.toDateString() === new Date().toDateString()
          ? {timeStyle:'short'} : {dateStyle:'short',timeStyle:'short'};
        reason += ' ' + acMessage('room.handoff_reset_time', {
          time: at.toLocaleString(AC_I18N.current(), options),
        });
      }
    }
  } else {
    return '';
  }
  return name(transfer.from) + ' → ' + name(transfer.to) + ': ' + reason;
}

function judgmentEntry(j) {
  const transfer = transferDetail(j.transfer);
  const el = event(judgmentLabel(j), (j.task ? j.task + ' · ' : '') + (transfer || j.detail), ['deny', 'blocked', 'undecided', 'revise', 'refused', 'escalated'].includes(j.judgment) ? 'warning' : 'status', j.seq, !transfer);
  // An applied amendment can be undone once; the run stops for an explicit Resume.
  if (j.kind === 'amendment' && j.judgment === 'applied' && !j.undone) {
    const undo = node('button', () => acMessage("room.amendment_undo"), 'small-button');
    undo.dataset.goalWrite='true';undo.onclick = async () => { try { await request({ kind: 'undo_amendment', id: j.id }); notice(() => acMessage("room.amendment_undone")); await poll(); } catch (e) { notice(e.message, true); } };
    el.querySelector('.event-body').append(undo);
  }
  return el;
}
