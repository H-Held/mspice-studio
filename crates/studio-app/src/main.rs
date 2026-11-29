// SPDX-License-Identifier: LicenseRef-Apache-2.0-with-Commons-Clause
// Copyright 2026 The MSpice Authors

//! Desktop application of MSpice Studio.

use std::io::Write;
use std::process::ExitCode;

use eframe::egui;
use studio_core::{Action, Error, State, about_lines};

const TITLE: &str = "MSpice Studio";

#[derive(Default)]
struct App {
    state: State,
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let mut action = None;
        egui::Panel::top("menu").show(ui, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| self.menu_item(ui, Action::Quit, &mut action));
                ui.menu_button("Help", |ui| {
                    self.menu_item(ui, Action::OpenAbout, &mut action);
                });
            });
        });
        egui::CentralPanel::default().show(ui, |_| {});
        if self.state.about_open() {
            let dialog = egui::Modal::new(egui::Id::unique("about")).show(ui.ctx(), |ui| {
                for line in about_lines() {
                    ui.label(line);
                }
                ui.button("Close").clicked()
            });
            if dialog.inner || dialog.should_close() {
                action = Some(Action::CloseAbout);
            }
        }
        if let Some(action) = action
            && let Err(error) = self.state.apply(action)
        {
            print_error(&error_line(&error));
        }
        if self.state.quit_requested() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl App {
    fn menu_item(&self, ui: &mut egui::Ui, item: Action, action: &mut Option<Action>) {
        let button = egui::Button::new(item.to_string());
        if ui
            .add_enabled(self.state.is_available(item), button)
            .clicked()
        {
            *action = Some(item);
            ui.close();
        }
    }
}

fn error_line(error: &Error) -> String {
    format!("error {}: {error}", error.code())
}

fn start_error(error: &dyn std::fmt::Display) -> String {
    error_line(&Error::Start {
        reason: error.to_string(),
    })
}

fn print_error(line: &str) {
    // Nothing left to do if stderr is closed. `eprintln!` would panic.
    let _ = writeln!(std::io::stderr(), "{line}");
}

fn main() -> ExitCode {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    match eframe::run_native(TITLE, options, Box::new(|_| Ok(Box::<App>::default()))) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            print_error(&start_error(&error));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_start_error_with_code_and_reason() {
        assert_eq!(
            start_error(&"no graphics adapter"),
            "error STU004: cannot start: no graphics adapter"
        );
    }
}
