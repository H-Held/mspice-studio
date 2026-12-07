// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;
use mspice_studio::{App, NAME_LABEL};
use studio_core::{FolderDialog, PROJECT_FOLDERS};

/// Folder dialog that returns a fixed answer and counts calls.
struct FakeDialog {
    answer: Option<PathBuf>,
}

impl FolderDialog for FakeDialog {
    fn pick_folder(&mut self, _title: &str) -> Option<PathBuf> {
        self.answer.clone()
    }
}

fn harness(answer: Option<&Path>, recent_file: Option<PathBuf>) -> Harness<'static, App> {
    let dialog = FakeDialog {
        answer: answer.map(Path::to_path_buf),
    };
    let app = App::new(Box::new(dialog), recent_file);
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    harness
}

fn new_project(harness: &mut Harness<'_, App>, name: &str) {
    harness
        .get_by_role_and_label(Role::Button, "New project")
        .click();
    harness.run();
    let field = harness.get_by_role_and_label(Role::TextInput, NAME_LABEL);
    field.focus();
    field.type_text(name);
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, "Create")
        .click();
    harness.run();
}

#[test]
fn start_screen_creates_project_and_shows_tree() {
    let parent = tempfile::tempdir().unwrap();
    let recent = parent.path().join("config").join("studio-recent.toml");
    let mut harness = harness(Some(parent.path()), Some(recent.clone()));
    harness.get_by_role_and_label(Role::Button, "Open project");
    harness.get_by_label("Recent projects");

    new_project(&mut harness, "Fan control");

    let dir = parent.path().join("Fan control");
    assert_eq!(
        harness.state().workspace().project().map(|p| p.dir()),
        Some(dir.as_path())
    );
    assert_eq!(harness.get_all_by_label("Fan control").count(), 2);
    for folder in PROJECT_FOLDERS {
        harness.get_by_label(folder);
        assert!(dir.join(folder).is_dir());
    }
    assert!(fs::read_to_string(&recent).unwrap().contains("Fan control"));
}

#[test]
fn start_screen_opens_recent_project() {
    let parent = tempfile::tempdir().unwrap();
    let recent = parent.path().join("studio-recent.toml");
    {
        let mut harness = harness(Some(parent.path()), Some(recent.clone()));
        new_project(&mut harness, "p");
    }
    let mut harness = harness(None, Some(recent));
    let link = parent.path().join("p").display().to_string();
    harness.get_by_label(&link).click();
    harness.run();
    assert_eq!(
        harness.state().workspace().project().map(|p| p.name()),
        Some("p")
    );
}

#[test]
fn start_screen_errors_show_exact_text() {
    let parent = tempfile::tempdir().unwrap();
    let mut harness = harness(Some(parent.path()), None);
    new_project(&mut harness, "a/b");

    harness.get_by_label(
        "error STU010: invalid project name 'a/b': use 1 to 64 letters, digits, '-', '_' or space",
    );
    assert!(harness.state().workspace().project().is_none());
    assert_eq!(fs::read_dir(parent.path()).unwrap().count(), 0);

    harness
        .get_by_role_and_label(Role::Button, "Cancel")
        .click();
    harness.run();
    assert!(harness.query_by_label(NAME_LABEL).is_none());
}

#[test]
fn start_screen_errors_open_without_project_file() {
    let folder = tempfile::tempdir().unwrap();
    let mut harness = harness(Some(folder.path()), None);
    harness
        .get_by_role_and_label(Role::Button, "Open project")
        .click();
    harness.run();
    harness.get_by_label(&format!(
        "error STU012: '{}' is not an MSpice Studio project (studio-project.toml missing)",
        folder.path().display()
    ));
    assert!(harness.state().workspace().project().is_none());
}

#[test]
fn start_screen_errors_close_project_shows_start_screen() {
    let parent = tempfile::tempdir().unwrap();
    let mut harness = harness(Some(parent.path()), None);
    new_project(&mut harness, "p");
    assert!(harness.query_by_label("Recent projects").is_none());

    harness.get_by_label("File").click();
    harness.run();
    harness
        .get_by_role_and_label(Role::Button, "Close project")
        .click();
    harness.run();
    assert!(harness.state().workspace().project().is_none());
    harness.get_by_label("Recent projects");
    harness.get_by_role_and_label(Role::Button, "New project");
}

#[test]
fn start_screen_marks_missing_recent_project() {
    let dir = tempfile::tempdir().unwrap();
    let gone = dir.path().join("gone");
    let recent = dir.path().join("studio-recent.toml");
    fs::write(
        &recent,
        format!(
            "projects = [{}]\n",
            toml_string(&gone.display().to_string())
        ),
    )
    .unwrap();
    let mut harness = harness(None, Some(recent.clone()));
    harness.get_by_label(&gone.display().to_string());
    harness.get_by_label("not found");

    harness
        .get_by_role_and_label(Role::Button, "Remove")
        .click();
    harness.run();
    assert!(harness.query_by_label("not found").is_none());
    assert!(
        !fs::read_to_string(&recent)
            .unwrap()
            .contains(&*gone.display().to_string())
    );
}

#[test]
fn dialog_cancel_changes_nothing() {
    let mut harness = harness(None, None);
    let before = harness.state().workspace().clone();
    for button in ["New project", "Open project"] {
        harness.get_by_role_and_label(Role::Button, button).click();
        harness.run();
        assert_eq!(*harness.state().workspace(), before, "{button}");
        assert!(harness.query_by_label(NAME_LABEL).is_none());
        assert!(harness.query_by_label_contains("error ").is_none());
    }
}

/// TOML basic string, enough for test paths.
fn toml_string(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}
