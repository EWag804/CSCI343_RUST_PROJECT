use eframe::egui;
use std::time::{Duration, Instant};

fn main() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 200.0]),
        ..Default::default()
    };
    eframe::run_native("My egui App", options, Box::new(|cc| Ok(Box::new(Clock::new(cc)))));
}

struct Clock {
    remaining_time : Duration,
    last_tick: Option<Instant>,
    running: bool,
}


impl Clock {

    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // Customize egui here with cc.egui_ctx.set_fonts and cc.egui_ctx.set_global_style.
        // Restore app state using cc.storage (requires the "persistence" feature).
        // Use the cc.gl (a glow::Context) to create graphics shaders and buffers that you can use
        // for e.g. egui::PaintCallback.
        Self::default()
    }

    fn restart(&mut self) {
        self.remaining_time = Duration::from_secs(90);
        self.last_tick = None;
        self.running = false;
    }
    
}


impl Default for Clock {
    fn default() -> Self {
        let init = Duration::from_secs(90);
        Self {
            remaining_time: init,
            last_tick: None,
            running: false,
        }
    }
}


impl eframe::App for Clock {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        if self.running {
            let now = Instant::now();
            if let Some(last) = self.last_tick {
                let delta = now.saturating_duration_since(last);
                self.remaining_time = self.remaining_time.saturating_sub(delta);
            }
            self.last_tick = Some(now);

            if self.remaining_time.is_zero(){
                self.running = false;
                self.last_tick = None;
            }
            else {
                ui.ctx().request_repaint_after(Duration::from_millis(50)); // Redraws for clock, only redraws if timer is running
            }
        }


        // Actual UI stuff
        egui::CentralPanel::default().show(ui, |ui| {

            let total_secs = self.remaining_time.as_secs();
            let mins = total_secs / 60;
            let secs = total_secs % 60;

            let color = if self.remaining_time.is_zero() {
                egui::Color32::LIGHT_RED
            } 
            else {
                ui.visuals().text_color()
            };

            ui.label(
                egui::RichText::new(format!("{mins:02}:{secs:02}"))
                .size(48.0)
                .monospace()
                .color(color),
            );

            if ui.button(if self.last_tick.is_some() { "Pause" } else { "Start" })
                .clicked(){ 
                    self.running = !self.running; 
                    self.last_tick = None; 
                }
            if ui.button("Reset").clicked(){ self.restart(); }

        });
    }
}