use super::*;

#[test]
fn exit_interpretation_is_scoped_to_the_assignment_and_expires_stale_requests() {
    let (root, mut store, report) = setup();
    let directive = cooperative::issue(&mut store, issue(&report), 1000).unwrap();
    assert!(cooperative::exit_directive(&mut store, &directive.address, 0).is_err());
    let current = cooperative::exit_directive(&mut store, &directive.address, 1200)
        .unwrap()
        .unwrap();
    assert_eq!(current.id, directive.id);
    assert_eq!(current.state, cooperative::State::Pending);
    let mut other = directive.address.clone();
    other.session_id = "different-session".into();
    assert!(cooperative::exit_directive(&mut store, &other, 1200).is_err());

    let expired = cooperative::exit_directive(&mut store, &directive.address, 3100)
        .unwrap()
        .unwrap();
    assert_eq!(expired.state, cooperative::State::Expired);
    assert!(
        cooperative::poll(&mut store, &directive.address, 3100)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        store.document("workflow").unwrap()["tasks"][0]["status"],
        "running"
    );
    drop(store);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn completed_checkpoint_is_not_reinterpreted_as_a_fresh_pending_directive() {
    let (root, mut store, report) = setup();
    let directive = cooperative::issue(&mut store, issue(&report), 1000).unwrap();
    cooperative::acknowledge(&mut store, ack(&directive, AckState::Accepted), 1500).unwrap();
    let mut completed = ack(&directive, AckState::Completed);
    completed.reported_at_ms = 1600;
    cooperative::acknowledge(&mut store, completed, 1600).unwrap();
    let outcome = cooperative::exit_directive(&mut store, &directive.address, 1700)
        .unwrap()
        .unwrap();
    assert_eq!(outcome.state, cooperative::State::Completed);
    assert!(
        cooperative::poll(&mut store, &directive.address, 1700)
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        store.document("workflow").unwrap()["tasks"][0]["status"],
        "running"
    );
    drop(store);
    std::fs::remove_dir_all(root).unwrap();
}
