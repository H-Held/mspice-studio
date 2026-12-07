// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

use std::path::PathBuf;

use studio_core::{Action, FolderDialog, NEW_PROJECT_TITLE, OPEN_PROJECT_TITLE, Recent, Workspace};

#[derive(Default)]
struct FakeDialog {
    answer: Option<PathBuf>,
    titles: Vec<String>,
}

impl FolderDialog for FakeDialog {
    fn pick_folder(&mut self, title: &str) -> Option<PathBuf> {
        self.titles.push(title.to_string());
        self.answer.clone()
    }
}

#[test]
fn new_project_flow_sets_project_and_recent() {
    let parent = tempfile::tempdir().unwrap();
    let recent = parent.path().join("studio-recent.toml");
    let mut dialog = FakeDialog {
        answer: Some(parent.path().to_path_buf()),
        ..FakeDialog::default()
    };
    let mut workspace = Workspace::new(Some(recent.clone()));
    assert!(!workspace.is_available(Action::CloseProject));

    workspace.apply(Action::NewProject, &mut dialog).unwrap();
    assert_eq!(dialog.titles, [NEW_PROJECT_TITLE]);
    assert_eq!(workspace.new_project_parent(), Some(parent.path()));

    workspace.create_project("a/b");
    assert_eq!(workspace.error().map(|e| e.code()), Some("STU010"));
    assert!(workspace.project().is_none());
    assert_eq!(workspace.new_project_parent(), Some(parent.path()));

    workspace.create_project("p");
    assert_eq!(workspace.error(), None);
    assert_eq!(workspace.new_project_parent(), None);
    let dir = parent.path().join("p");
    assert_eq!(workspace.project().map(|p| p.dir()), Some(dir.as_path()));
    assert_eq!(Recent::load(&recent).paths(), [dir]);

    assert!(workspace.is_available(Action::CloseProject));
    workspace.apply(Action::CloseProject, &mut dialog).unwrap();
    assert!(workspace.project().is_none());
}

#[test]
fn cancelled_dialog_changes_nothing() {
    let mut dialog = FakeDialog::default();
    let mut workspace = Workspace::new(None);
    let before = workspace.clone();
    workspace.apply(Action::NewProject, &mut dialog).unwrap();
    workspace.apply(Action::OpenProject, &mut dialog).unwrap();
    assert_eq!(dialog.titles, [NEW_PROJECT_TITLE, OPEN_PROJECT_TITLE]);
    assert_eq!(workspace, before);
}

#[test]
fn close_project_without_project_is_rejected() {
    let mut dialog = FakeDialog::default();
    let mut workspace = Workspace::new(None);
    let before = workspace.clone();
    let error = workspace
        .apply(Action::CloseProject, &mut dialog)
        .unwrap_err();
    assert_eq!(error.code(), "STU003");
    assert_eq!(error.to_string(), "action 'Close project' is not available");
    assert_eq!(workspace, before);
    assert!(dialog.titles.is_empty());
}

#[test]
fn open_error_keeps_current_project() {
    let parent = tempfile::tempdir().unwrap();
    let mut dialog = FakeDialog {
        answer: Some(parent.path().to_path_buf()),
        ..FakeDialog::default()
    };
    let mut workspace = Workspace::new(None);
    workspace.apply(Action::NewProject, &mut dialog).unwrap();
    workspace.create_project("p");
    let project = workspace.project().cloned();

    workspace.apply(Action::OpenProject, &mut dialog).unwrap();
    assert_eq!(workspace.error().map(|e| e.code()), Some("STU012"));
    assert_eq!(workspace.project().cloned(), project);
}

#[test]
fn unwritable_recent_file_does_not_stop_create() {
    let parent = tempfile::tempdir().unwrap();
    let blocker = parent.path().join("file");
    std::fs::write(&blocker, b"x").unwrap();
    let mut dialog = FakeDialog {
        answer: Some(parent.path().to_path_buf()),
        ..FakeDialog::default()
    };
    let mut workspace = Workspace::new(Some(blocker.join("studio-recent.toml")));
    workspace.apply(Action::NewProject, &mut dialog).unwrap();
    workspace.create_project("p");
    assert_eq!(workspace.project().map(|p| p.name()), Some("p"));
    assert_eq!(workspace.error(), None);
    assert_eq!(std::fs::read(&blocker).unwrap(), b"x");
}
