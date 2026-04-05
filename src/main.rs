mod parser;
mod executor;
mod builtins;

use eframe::egui;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::env;
use std::path::PathBuf;

use crate::parser::parse_line;
use crate::executor::execute_pipeline;

fn main() -> eframe::Result<()> {
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("Ubuntu Terminal"),
        ..Default::default()
    };

    if let Ok(img) = image::open(PathBuf::from("icon.png")) {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        let icon_data = egui::IconData {
            rgba: rgba.into_raw(),
            width,
            height,
        };
        options.viewport.icon = Some(std::sync::Arc::new(icon_data));
    }

    eframe::run_native(
        "Ubuntu Terminal",
        options,
        Box::new(|cc| {
            let mut visuals = egui::Visuals::dark();
            // Ubuntu Aubergine Purple
            visuals.panel_fill = egui::Color32::from_rgb(48, 10, 36); 
            visuals.override_text_color = Some(egui::Color32::from_rgb(255, 255, 255));
            
            // Remove borders/backgrounds for inline look
            visuals.widgets.inactive.bg_fill = egui::Color32::TRANSPARENT;
            visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
            visuals.widgets.hovered.bg_fill = egui::Color32::TRANSPARENT;
            visuals.widgets.hovered.bg_stroke = egui::Stroke::NONE;
            visuals.widgets.active.bg_fill = egui::Color32::TRANSPARENT;
            visuals.widgets.active.bg_stroke = egui::Stroke::NONE;
            visuals.selection.bg_fill = egui::Color32::from_rgb(114, 159, 207); // Blue highlight
            
            cc.egui_ctx.set_visuals(visuals);

            let mut style = (*cc.egui_ctx.style()).clone();
            // Increase font sizes universally
            for (_text_style, font_id) in style.text_styles.iter_mut() {
                font_id.size = 15.0; 
            }
            cc.egui_ctx.set_style(style);

            Box::new(TerminalApp::default())
        }),
    )
}

struct TerminalApp {
    output: String,
    input: String,
    receiver: Receiver<String>,
    sender: Sender<String>,
    is_executing: bool,
}

impl Default for TerminalApp {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Self {
            output: format!("Welcome to Ubuntu Terminal.\nType 'exit' to quit.\n\n"),
            input: String::new(),
            receiver,
            sender,
            is_executing: false,
        }
    }
}

impl TerminalApp {
    fn get_prompt_components() -> (String, String) {
        let user = env::var("USER").unwrap_or_else(|_| "user".to_string());
        // Sometimes HOSTNAME isn't set, try to default or fetch
        let host = env::var("HOSTNAME").unwrap_or_else(|_| "ubuntu".to_string());
        
        let cwd = env::current_dir().unwrap_or_default();
        let mut cwd_str = cwd.to_string_lossy().to_string();
        
        if let Some(home) = dirs::home_dir() {
            let home_str = home.to_string_lossy().to_string();
            if cwd_str.starts_with(&home_str) {
                cwd_str = cwd_str.replacen(&home_str, "~", 1);
            }
        }
        
        (format!("{}@{}", user, host), cwd_str)
    }
}

impl eframe::App for TerminalApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        while let Ok(msg) = self.receiver.try_recv() {
            if msg == "\u{0}" {
                self.is_executing = false;
            } else {
                self.output.push_str(&msg);
            }
        }

        let frame = egui::Frame::central_panel(&ctx.style()).inner_margin(12.0);
        
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            // Output area
            egui::ScrollArea::vertical()
                .auto_shrink([false; 2])
                .max_height(ui.available_height() - 24.0)
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    let textedit = egui::TextEdit::multiline(&mut self.output)
                        .font(egui::FontId::monospace(15.0))
                        .text_color(egui::Color32::from_rgb(255, 255, 255)) // Pure white output
                        .frame(false)
                        .desired_width(f32::INFINITY)
                        .interactive(false); 
                    ui.add(textedit);
                });

            ui.add_space(8.0);

            // Input area
            ui.horizontal(|ui| {
                let (user_host, cwd_str) = Self::get_prompt_components();
                
                // Ubuntu default Bash layout: user@host is green, `:` is white, cwd is blue, `$` is white
                ui.add(egui::Label::new(
                    egui::RichText::new(&user_host)
                        .color(egui::Color32::from_rgb(138, 226, 52)) // Tango Green
                        .font(egui::FontId::monospace(15.0))
                ));
                
                ui.add(egui::Label::new(
                    egui::RichText::new(":")
                        .color(egui::Color32::from_rgb(255, 255, 255))
                        .font(egui::FontId::monospace(15.0))
                ));
                
                ui.add(egui::Label::new(
                    egui::RichText::new(&cwd_str)
                        .color(egui::Color32::from_rgb(114, 159, 207)) // Tango Blue
                        .font(egui::FontId::monospace(15.0))
                ));
                
                ui.add(egui::Label::new(
                    egui::RichText::new("$")
                        .color(egui::Color32::from_rgb(255, 255, 255))
                        .font(egui::FontId::monospace(15.0))
                ));

                let response = ui.add_enabled(
                    !self.is_executing,
                    egui::TextEdit::singleline(&mut self.input)
                        .font(egui::FontId::monospace(15.0))
                        .text_color(egui::Color32::from_rgb(255, 255, 255))
                        .frame(false)
                        .desired_width(f32::INFINITY)
                );

                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if !self.input.trim().is_empty() {
                        let cmd_str = self.input.clone();
                        self.input.clear();
                        
                        self.output.push_str(&format!("\n{}:{}$ {}\n", user_host, cwd_str, cmd_str));
                        
                        if let Some(pipeline) = parse_line(&cmd_str) {
                            self.is_executing = true;
                            execute_pipeline(pipeline, self.sender.clone());
                        }
                    }
                    response.request_focus();
                }

                if !self.is_executing && !response.has_focus() {
                    response.request_focus();
                }
            });
        });

        if self.is_executing {
            ctx.request_repaint();
        }
    }
}
