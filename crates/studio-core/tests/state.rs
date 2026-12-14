// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The LoHuWiKa Authors

use studio_core::{Action, State};

#[test]
fn opens_and_closes_about_dialog() {
    let mut state = State::default();
    assert!(!state.about_open());
    assert!(state.is_available(Action::OpenAbout));
    assert!(!state.is_available(Action::CloseAbout));

    assert_eq!(state.apply(Action::OpenAbout), Ok(()));
    assert!(state.about_open());
    assert!(!state.is_available(Action::OpenAbout));
    assert!(state.is_available(Action::CloseAbout));

    assert_eq!(state.apply(Action::CloseAbout), Ok(()));
    assert_eq!(state, State::default());
}

#[test]
fn quit_sets_quit_request() {
    let mut state = State::default();
    assert!(!state.quit_requested());
    assert_eq!(state.apply(Action::Quit), Ok(()));
    assert!(state.quit_requested());
}

#[track_caller]
fn assert_rejected(state: &mut State, action: Action, text: &str) {
    let before = state.clone();
    assert!(!state.is_available(action));
    let error = state.apply(action).err();
    assert_eq!(error.as_ref().map(|e| e.code()), Some("STU003"));
    assert_eq!(error.map(|e| e.to_string()).as_deref(), Some(text));
    assert_eq!(*state, before);
}

#[test]
fn rejects_unavailable_action_without_changing_state() {
    let mut state = State::default();
    assert_rejected(
        &mut state,
        Action::CloseAbout,
        "action 'Close about' is not available",
    );
    assert_eq!(state.apply(Action::OpenAbout), Ok(()));
    assert!(state.about_open());
    assert_rejected(
        &mut state,
        Action::OpenAbout,
        "action 'About' is not available",
    );
}

#[test]
fn rejects_every_action_after_quit() {
    let mut state = State::default();
    assert_eq!(state.apply(Action::Quit), Ok(()));
    for (action, name) in [
        (Action::OpenAbout, "About"),
        (Action::CloseAbout, "Close about"),
        (Action::Quit, "Quit"),
    ] {
        assert_rejected(
            &mut state,
            action,
            &format!("action '{name}' is not available"),
        );
    }
}
