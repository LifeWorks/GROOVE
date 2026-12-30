//! Read back the actual welcome frame or a loaded template. No files are written.
use eframe::egui::{self, ViewportCommand};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Default, Clone)]
pub struct DisplayCheck {
    ready: Arc<AtomicBool>,
    paints: u8,
    pub geometry: bool,
    pub backend: &'static str,
}
impl DisplayCheck {
    pub fn passed(&self) -> bool {
        self.ready.load(Ordering::Relaxed)
    }

    pub fn update(
        &mut self,
        ctx: &egui::Context,
        editor: Option<&crate::Draft>,
        error: Option<&str>,
    ) {
        if self.geometry && self.paints == 0 {
            let result = if let Some(e) = error {
                Err(e.to_owned())
            } else if let Some(result) = editor.and_then(crate::Draft::geometry_frame) {
                result
            } else {
                return;
            };
            match result {
                Ok(summary) => println!("{summary}"),
                Err(message) => {
                    eprintln!("Cannot load template geometry. {message}");
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                    return;
                }
            }
        }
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
