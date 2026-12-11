// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

// Whole file is test code: helpers may unwrap like the tests (clippy.toml allow-*-in-tests).
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use mspice_studio::{App, ENGINE_LABEL, NAME_LABEL};
use studio_core::{Error, FolderDialog, PROJECT_FOLDERS, RunEvent, RunHandle, RunRequest, Runner};

/// Folder dialog that returns a fixed answer and counts calls.
struct FakeDialog {
    answer: Option<PathBuf>,
}

impl FolderDialog for FakeDialog {
    fn pick_folder(&mut self, _title: &str) -> Option<PathBuf> {
        self.answer.clone()
    }
}

/// What the fake runner was asked to do; the test sets the end state.
#[derive(Default)]
struct Calls {
    starts: Vec<PathBuf>,
    stops: usize,
    /// Event `poll` returns while a run is active; `None` = still running.
    end: Option<RunEvent>,
    active: bool,
    setting: Option<PathBuf>,
}

/// In-process runner: no process, never blocks.
struct FakeRunner {
    calls: Arc<Mutex<Calls>>,
    last: RunEvent,
}

impl FakeRunner {
    fn new(calls: Arc<Mutex<Calls>>) -> Self {
        Self {
            calls,
            last: RunEvent::Idle,
        }
    }
}

impl Runner for FakeRunner {
    fn start(&mut self, request: RunRequest) -> Result<RunHandle, Error> {
        let mut calls = self.calls.lock().unwrap();
        if calls.active {
            return Err(Error::RunActive);
        }
        calls.starts.push(request.case.clone());
        calls.active = true;
        calls.end = None;
        let result = request.results_dir.join("fake.csv");
        self.last = RunEvent::Running;
        Ok(RunHandle {
            case: request.case,
            result,
        })
    }

    fn stop(&mut self) {
        let mut calls = self.calls.lock().unwrap();
        calls.stops += 1;
        if calls.active {
            calls.end = Some(RunEvent::Stopped);
        }
    }

    fn poll(&mut self) -> RunEvent {
        let mut calls = self.calls.lock().unwrap();
        if calls.active
            && let Some(end) = calls.end.clone()
        {
            calls.active = false;
            self.last = end;
        }
        self.last.clone()
    }

    fn set_engine_setting(&mut self, setting: Option<PathBuf>) {
        self.calls.lock().unwrap().setting = setting;
    }
}

fn harness(answer: Option<&Path>, recent_file: Option<PathBuf>) -> Harness<'static, App> {
    let dialog = FakeDialog {
        answer: answer.map(Path::to_path_buf),
    };
    let app = App::new(
        Box::new(dialog),
        recent_file,
        None,
        Box::new(FakeRunner::new(Arc::default())),
    );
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

/// Project with two cases, opened in the app; the fake runner's calls.
fn run_harness(
    settings_file: Option<PathBuf>,
) -> (tempfile::TempDir, Harness<'static, App>, Arc<Mutex<Calls>>) {
    let parent = tempfile::tempdir().unwrap();
    let calls = Arc::new(Mutex::new(Calls::default()));
    let dialog = FakeDialog {
        answer: Some(parent.path().to_path_buf()),
    };
    let app = App::new(
        Box::new(dialog),
        None,
        settings_file,
        Box::new(FakeRunner::new(calls.clone())),
    );
    let mut harness = Harness::new_ui_state(|ui, app: &mut App| app.show(ui), app);
    harness.run();
    new_project(&mut harness, "Runs");
    let cases = parent.path().join("Runs").join("cases");
    fs::write(cases.join("rc.cir"), "* rc\n").unwrap();
    fs::write(cases.join("buck.cir"), "* buck\n").unwrap();
    harness.run();
    (parent, harness, calls)
}

fn click(harness: &mut Harness<'_, App>, label: &str) {
    harness.get_by_role_and_label(Role::Button, label).click();
    harness.run();
}

fn enabled(harness: &Harness<'_, App>, label: &str) -> bool {
    !harness
        .get_by_role_and_label(Role::Button, label)
        .accesskit_node()
        .is_disabled()
}

#[test]
fn run_does_not_block() {
    let (parent, mut harness, calls) = run_harness(None);
    harness.get_by_label("Idle");
    assert!(!enabled(&harness, "Run"), "Run needs a case");
    harness.get_by_label("rc.cir").click();
    harness.run();
    click(&mut harness, "Run");
    let case = parent.path().join("Runs").join("cases").join("rc.cir");
    assert_eq!(calls.lock().unwrap().starts, [case]);
    harness.get_by_label("Running: rc.cir");
    // 60 frames while the engine runs: no frame waits for it.
    let start = std::time::Instant::now();
    for _ in 0..60 {
        harness.step();
    }
    assert!(start.elapsed() < std::time::Duration::from_secs(10));
    harness.get_by_label("Running: rc.cir");
    assert!(!enabled(&harness, "Run"));
    assert!(enabled(&harness, "Stop"));
    click(&mut harness, "Stop");
    harness.get_by_label("Stopped");
    assert_eq!(calls.lock().unwrap().stops, 1);
    assert!(enabled(&harness, "Run"));
    assert!(!enabled(&harness, "Stop"));
}

#[test]
fn run_shows_result_and_failure() {
    let (parent, mut harness, calls) = run_harness(None);
    harness.get_by_label("buck.cir").click();
    harness.run();
    click(&mut harness, "Run");
    let results = parent.path().join("Runs").join("results");
    fs::write(results.join("buck-20261211T120000Z.csv"), "time\n").unwrap();
    calls.lock().unwrap().end = Some(RunEvent::Finished {
        result: results.join("buck-20261211T120000Z.csv"),
    });
    harness.run();
    harness.get_by_label("Finished: buck-20261211T120000Z.csv");
    harness.get_by_label("buck-20261211T120000Z.csv");
    click(&mut harness, "Run");
    calls.lock().unwrap().end = Some(RunEvent::Failed {
        error: Error::RunFailed {
            line: "boom".to_string(),
        },
    });
    harness.run();
    harness.get_by_label("Failed: error STU031: simulation failed: boom");
}

#[test]
fn run_start_error_shows_exact_text() {
    let (_parent, mut harness, calls) = run_harness(None);
    harness.get_by_label("rc.cir").click();
    harness.run();
    calls.lock().unwrap().active = true;
    click(&mut harness, "Run");
    harness.get_by_label("error STU032: a simulation is already running");
    harness.get_by_label("Idle");
}

#[test]
fn close_stops_run() {
    let (_parent, mut harness, calls) = run_harness(None);
    harness.get_by_label("rc.cir").click();
    harness.run();
    click(&mut harness, "Run");
    harness.get_by_label("File").click();
    harness.run();
    click(&mut harness, "Close project");
    assert_eq!(
        calls.lock().unwrap().stops,
        1,
        "close project stops the run"
    );
    drop(harness);
    // Closing Studio (the app is dropped) stops again; the runner ends the process.
    assert_eq!(calls.lock().unwrap().stops, 2);
}

#[test]
fn settings_save_engine_path() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("studio-settings.toml");
    let (_parent, mut harness, calls) = run_harness(Some(file.clone()));
    harness.get_by_label("File").click();
    harness.run();
    click(&mut harness, "Settings");
    let field = harness.get_by_role_and_label(Role::TextInput, ENGINE_LABEL);
    field.focus();
    field.type_text("/opt/mspice/mspice");
    harness.run();
    click(&mut harness, "Save");
    assert_eq!(
        harness.state().settings().mspice_path,
        Some(PathBuf::from("/opt/mspice/mspice"))
    );
    assert_eq!(
        calls.lock().unwrap().setting,
        Some(PathBuf::from("/opt/mspice/mspice"))
    );
    assert_eq!(
        studio_core::Settings::load(&file).mspice_path,
        Some(PathBuf::from("/opt/mspice/mspice"))
    );
}
