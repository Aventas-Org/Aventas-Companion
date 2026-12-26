//! Aventas dark: the website's midnight navy, heated red and gold signal.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Theme, Vec2, Visuals,
};

pub const BG: Color32 = Color32::from_rgb(0x06, 0x13, 0x19);
pub const SIDEBAR: Color32 = Color32::from_rgb(0x09, 0x1A, 0x23);
pub const PANEL: Color32 = Color32::from_rgb(0x0F, 0x20, 0x2C);
pub const HOVER: Color32 = Color32::from_rgb(0x14, 0x29, 0x37);
pub const LINE: Color32 = Color32::from_rgb(0x1E, 0x33, 0x40);
pub const EDGE: Color32 = Color32::from_rgb(0x49, 0x5C, 0x69);
pub const TEXT: Color32 = Color32::from_rgb(0xE4, 0xE7, 0xE6);
pub const MUTED: Color32 = Color32::from_rgb(0x9C, 0xA8, 0xAA);
/// Brand red: actions and the current page only, never "loss".
pub const RED: Color32 = Color32::from_rgb(0xC4, 0x37, 0x31);
pub const RED_HOVER: Color32 = Color32::from_rgb(0xD2, 0x45, 0x3E);
pub const GOLD: Color32 = Color32::from_rgb(0xE6, 0xBA, 0x70);
/// Chart marks. Checked for colour-blind separation against `BG` and `PANEL`.
pub const WIN: Color32 = Color32::from_rgb(0xC9, 0x8F, 0x2E);
pub const LOSS: Color32 = Color32::from_rgb(0x35, 0x83, 0xC2);

pub const RADIUS: CornerRadius = CornerRadius::same(6);

fn family(name: &str) -> FontFamily {
    FontFamily::Name(name.into())
}

pub fn body(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn medium(size: f32) -> FontId {
    FontId::new(size, family("medium"))
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, family("semibold"))
}

/// Inter Medium with fixed-width digits, for figures that line up.
pub fn number(size: f32) -> FontId {
    FontId::new(size, family("number"))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let faces: [(&str, FontFamily, &'static [u8]); 4] = [
        ("inter", FontFamily::Proportional, include_bytes!("../assets/fonts/Inter-Regular.ttf")),
        ("inter-medium", family("medium"), include_bytes!("../assets/fonts/Inter-Medium.ttf")),
        ("inter-semibold", family("semibold"), include_bytes!("../assets/fonts/Inter-SemiBold.ttf")),
        ("inter-number", family("number"), include_bytes!("../assets/fonts/Inter-Tabular.ttf")),
    ];
    for (name, family, bytes) in faces {
        fonts.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
        let mut chain = vec![name.to_owned()];
        chain.extend(fallback.iter().cloned());
        fonts.families.insert(family, chain);
    }
    ctx.set_fonts(fonts);
    ctx.set_theme(Theme::Dark);

    ctx.all_styles_mut(|style| {
        style.text_styles = [
            (TextStyle::Small, body(12.0)),
            (TextStyle::Body, body(14.0)),
            (TextStyle::Button, medium(14.0)),
            (TextStyle::Heading, semibold(22.0)),
            (TextStyle::Monospace, number(14.0)),
        ]
        .into();
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(12.0, 7.0);
        style.spacing.interact_size.y = 32.0;
        style.interaction.selectable_labels = false;

        let mut v = Visuals::dark();
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.window_stroke = Stroke::new(1.0, EDGE);
        v.extreme_bg_color = SIDEBAR;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = RED;
        v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        v.hyperlink_color = GOLD;
        for (state, fill, edge) in [
            (&mut v.widgets.noninteractive, PANEL, LINE),
            (&mut v.widgets.inactive, PANEL, EDGE),
            (&mut v.widgets.hovered, HOVER, MUTED),
            (&mut v.widgets.active, HOVER, GOLD),
            (&mut v.widgets.open, HOVER, EDGE),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0, edge);
            state.fg_stroke = Stroke::new(1.0, TEXT);
            state.corner_radius = RADIUS;
            state.expansion = 0.0;
        }
        style.visuals = v;
    });
}
