//! An optional installation check of the actual desktop, GL driver and display.
//! The frame stays in-process. No project is read and nothing is written.
use eframe::egui::{self, ViewportCommand};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Default, Clone)]
pub struct DisplayCheck {
    ready: Arc<AtomicBool>,
    paints: u8,
    pub backend: &'static str,
}
impl DisplayCheck {
    pub fn passed(&self) -> bool {
        self.ready.load(Ordering::Relaxed)
    }

    pub fn update(&mut self, ctx: &egui::Context) {
        self.paints = self.paints.saturating_add(1);
        if self.paints == 1 {
            // Request one visible frame after the window has been laid out.
            ctx.request_repaint();
        } else if self.paints == 2 {
            let ok = Arc::clone(&self.ready);
            let window = ctx.clone();
            let backend = self.backend;
            ctx.request_screenshot(move |frame| {
                let [width, height] = frame.resolution();
                let varied = frame
                    .pixels()
                    .first()
                    .is_some_and(|first| frame.pixels().iter().any(|v| v != first));
                if width > 0 && height > 0 && varied {
                    println!("GROOVE Studio display ready • {width} × {height} • {backend}");
                    ok.store(true, Ordering::Relaxed);
                }
                window.send_viewport_cmd(ViewportCommand::Close);
            });
        }
    }
}
