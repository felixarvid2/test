//! Huvudfönstret.

use std::path::PathBuf;

pub struct App {}

impl App {
    pub fn new(_cc: &eframe::CreationContext<'_>, _file: Option<PathBuf>) -> Self {
        todo!()
    }
}

impl eframe::App for App {
    fn ui(&mut self, _ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {
        todo!()
    }
}
