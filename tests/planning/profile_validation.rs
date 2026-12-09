use super::*;
use agentconductor::{
    plan::QuotaCommand,
    protocol::{EventKind, Provider},
};

#[test]
fn custom_cli_metadata_and_checkpoint_bootstrap_are_bounded() {
    let mut valid = plan();
    valid.agents[0].quota_command = Some(QuotaCommand {
        args: vec!["quota".into()],
        timeout_seconds: 30,
        output_pointer: Some("/quota".into()),
    });
    valid.agents[0]
        .event_types
        .insert("done".into(), EventKind::Result);
    valid.agents[0].session_id_pointer = Some("/session/id".into());
    assert!(valid.validate().is_ok());

    let mut bad = Vec::new();
    let mut p = valid.clone();
    p.agents[0].quota_command.as_mut().unwrap().timeout_seconds = 0;
    bad.push(p);
    let mut p = valid.clone();
    p.agents[0].quota_command.as_mut().unwrap().args = vec!["x".into(); 65];
    bad.push(p);
    let mut p = valid.clone();
    p.agents[0].quota_command.as_mut().unwrap().args = vec!["nul\0value".into()];
    bad.push(p);
    let mut p = valid.clone();
    p.agents[0].quota_command.as_mut().unwrap().output_pointer = Some("missing-slash".into());
    bad.push(p);
    let mut p = valid.clone();
    p.agents[0]
        .event_types
        .insert("\n".into(), EventKind::Progress);
    bad.push(p);
    let mut p = valid.clone();
    p.agents[0]
        .environment
        .insert("AC_CHECKPOINT_FAKE".into(), "owned-by-controller".into());
    bad.push(p);
    let mut p = valid.clone();
    p.agents[0].parser = Provider::Claude;
    bad.push(p);
    let mut p = valid.clone();
    p.agents[0].max_sessions = 0;
    bad.push(p);
    let mut p = valid.clone();
    p.agents[0].executable = "/bin/sh".into();
    bad.push(p);
    for candidate in bad {
        assert!(candidate.validate().is_err());
    }
}
