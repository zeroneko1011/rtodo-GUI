use eframe::egui;
use std::sync::Arc;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([420.0, 450.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Rust ToDo アプリ",
        options,
        Box::new(|cc| {
            setup_japanese_font(&cc.egui_ctx);
            Ok(Box::new(TodoApp::default()))
        }),
    )
}

fn setup_japanese_font(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Ok(font_bytes) = std::fs::read("C:/Windows/Fonts/meiryo.ttc") {
        fonts.font_data.insert(
            "japanese".to_owned(),
            Arc::new(egui::FontData::from_owned(font_bytes)),
        );
        fonts
            .families
            .get_mut(&egui::FontFamily::Proportional)
            .unwrap()
            .insert(0, "japanese".to_owned());
        ctx.set_fonts(fonts);
    }
}

struct TodoItem {
    title: String,
    done: bool,
}

#[derive(Default)]
struct TodoApp {
    input: String,
    todos: Vec<TodoItem>,
}

impl eframe::App for TodoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("マイ ToDo アプリ");

            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.input);
                if ui.button("追加").clicked() {
                    let text = self.input.trim();
                    if !text.is_empty() {
                        self.todos.push(TodoItem {
                            title: text.to_string(),
                            done: false,
                        });
                        self.input.clear();
                    }
                }
            });

            let mut remaining = 0;
            for todo in &self.todos {
                if !todo.done {
                    remaining += 1;
                }
            }
            ui.label(format!("未完了のタスク: {} 件", remaining));

            ui.separator();

            let mut delete_index = None;

            for (i, todo) in self.todos.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    ui.checkbox(&mut todo.done, todo.title.as_str());
                    if ui.button("削除").clicked() {
                        delete_index = Some(i);
                    }
                });
            }

            if let Some(index) = delete_index {
                self.todos.remove(index);
            }
        });
    }
}
