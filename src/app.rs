use std::path::Path;

use crate::fsystem::{get_fpaths_from_dirs, replace_word_in_fname};
use egui::{ProgressBar, TextEdit};

pub struct FRenamerApp {
    old_text: String,
    new_text: String,
    dir_path: String,

    is_running: bool,
    progress: f32,
    total: usize,
    processed: usize,
    success: usize,
    errors: usize,
    status_msg: Option<String>,
}

impl FRenamerApp {
    fn reset(&mut self) {
        self.is_running = true;
        self.progress = 0.0;
        self.processed = 0;
        self.success = 0;
        self.errors = 0;
        self.status_msg = None;
    }
}

impl Default for FRenamerApp {
    fn default() -> Self {
        Self {
            old_text: String::new(),
            new_text: String::new(),
            dir_path: String::new(),
            is_running: false,
            progress: 0.,
            total: 0,
            processed: 0,
            success: 0,
            errors: 0,
            status_msg: None,
        }
    }
}

impl eframe::App for FRenamerApp {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.set_width(300.);
                ui.spacing_mut().item_spacing.y = 8.;
                let w_desired = 300.;
                ui.add(
                    TextEdit::singleline(&mut self.old_text)
                        .hint_text("Old text")
                        .desired_width(w_desired),
                );
                ui.add(
                    TextEdit::singleline(&mut self.new_text)
                        .hint_text("New text")
                        .desired_width(w_desired),
                );
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    ui.add(
                        TextEdit::singleline(&mut self.dir_path)
                            .hint_text("Directory path")
                            .desired_width(230.),
                    );

                    if ui.button("Explore").clicked() {
                        if let Some(path) = rfd::FileDialog::new().pick_folder() {
                            self.dir_path = path.display().to_string();
                        }
                    }
                });
                let replace_btn = ui.button("Replace");

                if replace_btn.clicked() && !self.is_running {
                    self.reset();

                    let dir_clone = self.dir_path.clone();
                    let old_clone = self.old_text.clone();
                    let new_clone = self.new_text.clone();

                    let path = Path::new(&dir_clone);
                    match get_fpaths_from_dirs(path) {
                        Ok(files) => {
                            self.total = files.len();
                            if self.total == 0 {
                                self.progress = 1.;
                                self.status_msg = Some("ℹ️ No files found.".to_string());
                                return;
                            }

                            for file_path in files {
                                self.processed += 1;
                                self.progress = self.processed as f32 / self.total as f32;

                                match replace_word_in_fname(&file_path, &old_clone, &new_clone) {
                                    Ok(_) => self.success += 1,
                                    Err(_) => self.errors += 1,
                                }
                            }

                            if self.errors == 0 && self.success > 0 {
                                self.status_msg =
                                    Some(format!("✅ Success! {} files renamed.", self.success));
                            } else if self.success > 0 {
                                self.status_msg = Some(format!(
                                    "⚠️ Partial: {} OK, {} errors.",
                                    self.success, self.errors
                                ));
                            } else {
                                self.status_msg = Some("❌ No files renamed.".to_string());
                            }
                        }
                        Err(e) => {
                            self.status_msg = Some(format!("❌ Error: {}", e));
                        }
                    }
                    self.is_running = false;
                }

                // Рисуем прогресс-бар и статус
                if self.is_running || self.progress > 0.0 {
                    ui.label("Progress:");
                    ui.add(
                        ProgressBar::new(self.progress)
                            .show_percentage()
                            .animate(true),
                    );

                    if self.is_running {
                        ui.label(format!(
                            "Processing {} of {}...",
                            self.processed, self.total
                        ));
                    }
                }
            });
        });
    }
}
