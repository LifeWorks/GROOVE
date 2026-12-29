use eframe::egui::{
    self, Align, Button, Color32 as Color, FontId, Frame, Layout, RichText, Stroke, TextStyle, Ui,
    vec2,
};

pub const NAVY: Color = Color::from_rgb(21, 42, 62);
pub const SEA: Color = Color::from_rgb(0, 107, 106);
pub const MINT: Color = Color::from_rgb(111, 229, 196);
pub const PALETTE: [Color; 8] = [
    SEA,
    Color::from_rgb(187, 80, 29),
    Color::from_rgb(74, 82, 183),
    Color::from_rgb(158, 48, 113),
    Color::from_rgb(29, 113, 176),
    Color::from_rgb(112, 102, 12),
    Color::from_rgb(28, 120, 68),
    Color::from_rgb(153, 54, 49),
];
pub fn ink(ui: &Ui) -> Color {
    if ui.visuals().dark_mode {
        Color::from_rgb(230, 239, 242)
    } else {
        NAVY
    }
}
pub fn muted(ui: &Ui) -> Color {
    if ui.visuals().dark_mode {
        Color::from_rgb(170, 193, 202)
    } else {
        Color::from_rgb(75, 98, 117)
    }
}
pub fn accent(ui: &Ui) -> Color {
    if ui.visuals().dark_mode { MINT } else { SEA }
}
pub fn warn(ui: &Ui) -> Color {
    if ui.visuals().dark_mode {
        Color::from_rgb(255, 183, 143)
    } else {
        Color::from_rgb(164, 54, 16)
    }
}
pub fn paper(ui: &Ui) -> Color {
    if ui.visuals().dark_mode {
        Color::from_rgb(27, 42, 55)
    } else {
        Color::from_rgb(240, 245, 248)
    }
}
pub fn soft(ui: &Ui) -> Color {
    if ui.visuals().dark_mode {
        Color::from_rgb(30, 69, 76)
    } else {
        Color::from_rgb(220, 242, 238)
    }
}
pub fn line(ui: &Ui) -> Stroke {
    Stroke::new(
        1.,
        if ui.visuals().dark_mode {
            Color::from_rgb(63, 83, 97)
        } else {
            Color::from_rgb(212, 224, 231)
        },
    )
}
pub fn primary(text: &str) -> Button<'static> {
    Button::new(RichText::new(text.to_owned()).color(Color::WHITE).strong())
        .fill(SEA)
        .min_size(vec2(0., 32.))
}
pub fn danger(text: &str) -> Button<'static> {
    Button::new(RichText::new(text.to_owned()).strong().color(Color::WHITE))
        .fill(Color::from_rgb(163, 57, 34))
        .min_size(vec2(0., 32.))
}
pub fn kicker(ui: &mut Ui, text: &str) {
    ui.label(
        RichText::new(text.to_uppercase())
            .size(11.)
            .strong()
            .extra_letter_spacing(1.1)
            .color(muted(ui)),
    );
}
pub fn heading(ui: &mut Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).color(ink(ui)).size(23.).strong());
    if !subtitle.is_empty() {
        ui.colored_label(muted(ui), subtitle);
    }
    ui.add_space(4.);
}
pub fn faint(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).size(13.).color(muted(ui)));
}
pub fn inset(ui: &Ui) -> Frame {
    Frame::new()
        .inner_margin(12)
        .corner_radius(6)
        .fill(paper(ui))
}
pub fn ellipsis(ui: &mut Ui, text: impl Into<String>) {
    let s = text.into();
    ui.add(egui::Label::new(s.as_str()).truncate())
        .on_hover_text(s);
}
pub fn right(ui: &mut Ui, buttons: impl FnOnce(&mut Ui)) {
    ui.with_layout(Layout::right_to_left(Align::Center), buttons);
}
pub fn shortcut(ui: &Ui, key: egui::Key) -> bool {
    ui.is_enabled()
        && ui.input(|i| {
            // Frame-end modifiers can be empty after a quick press and release.
            i.events.iter().any(|e| {
                matches!(e,
                egui::Event::Key { key: k, pressed: true, repeat: false, modifiers: m, .. }
                    if *k == key && m.command && !m.shift && !m.alt)
            })
        })
}
pub fn hot(ui: &Ui, key: egui::Key) -> bool {
    ui.is_enabled()
        && ui.input(|i| {
            i.events.iter().any(|e| {
                matches!(e,
           egui::Event::Key{key: k, pressed:true, repeat:false, modifiers:m,..}
           if *k==key && m.alt && !m.shift && !m.command && !m.ctrl)
            })
        })
}
pub fn logo(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(34., 30.), egui::Sense::hover());
    let p = ui.painter();
    for (i, v) in [7., 15., 23., 17., 10.].into_iter().enumerate() {
        let at = r.left_center() + vec2(4. + i as f32 * 6., 0.);
        let c = if i == 2 { Color::WHITE } else { MINT };
        p.line_segment(
            [at - vec2(0., v * 0.5), at + vec2(0., v * 0.5)],
            Stroke::new(3., c),
        );
    }
}
pub fn style(ctx: &egui::Context, night: bool) {
    ctx.set_theme(if night {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = vec2(9., 7.);
        s.spacing.button_padding = vec2(11., 6.);
        s.spacing.interact_size.y = 26.;
        s.spacing.combo_width = 140.;
        s.text_styles
            .insert(TextStyle::Body, FontId::proportional(14.));
        s.text_styles
            .insert(TextStyle::Button, FontId::proportional(14.));
        s.text_styles
            .insert(TextStyle::Monospace, FontId::monospace(13.5));
        s.text_styles
            .insert(TextStyle::Small, FontId::proportional(12.));
        let v = &mut s.visuals;
        v.selection.bg_fill = if night {
            Color::from_rgb(31, 86, 88)
        } else {
            Color::from_rgb(200, 234, 229)
        };
        v.selection.stroke.color = if night { MINT } else { SEA };
        v.panel_fill = if night {
            Color::from_rgb(19, 32, 45)
        } else {
            Color::WHITE
        };
        v.window_fill = v.panel_fill;
        v.override_text_color = Some(if night {
            Color::from_rgb(221, 233, 240)
        } else {
            Color::from_rgb(30, 54, 74)
        });
        v.extreme_bg_color = if night {
            Color::from_rgb(16, 26, 36)
        } else {
            Color::from_rgb(248, 250, 252)
        };
        let edge = if night {
            Color::from_rgb(62, 83, 98)
        } else {
            Color::from_rgb(203, 217, 225)
        };
        v.widgets.noninteractive.bg_stroke = Stroke::new(1., edge);
        v.widgets.inactive.bg_stroke = Stroke::new(1., edge);
        v.widgets.inactive.weak_bg_fill = if night {
            Color::from_rgb(38, 55, 71)
        } else {
            Color::from_rgb(247, 250, 252)
        };
        v.widgets.hovered.weak_bg_fill = if night {
            Color::from_rgb(41, 77, 85)
        } else {
            Color::from_rgb(226, 242, 240)
        };
        v.widgets.hovered.bg_stroke = Stroke::new(1., if night { MINT } else { SEA });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn use_modifiers_from_the_matching_press_only() {
        let key = |key, pressed, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            modifiers,
            repeat: false,
        };
        let cmd = egui::Modifiers {
            command: true,
            ctrl: true,
            ..Default::default()
        };
        let bare = egui::Modifiers::NONE;
        let input = egui::RawInput {
            events: vec![
                key(egui::Key::E, true, cmd),
                key(egui::Key::E, false, bare),
                key(egui::Key::S, true, bare),
                key(egui::Key::O, true, cmd),
                key(egui::Key::O, false, bare),
            ],
            ..Default::default()
        };
        let mut frame = egui::Context::default().run_ui(input, |ui| {
            assert!(shortcut(ui, egui::Key::E));
            assert!(shortcut(ui, egui::Key::O));
            assert!(!shortcut(ui, egui::Key::S));
            assert!(!hot(ui, egui::Key::E));
            ui.add_enabled_ui(false, |ui| assert!(!shortcut(ui, egui::Key::E)));
        });
        // There is no renderer in this keyboard-only test.
        frame.textures_delta.clear();
    }
}
