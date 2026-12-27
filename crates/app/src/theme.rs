//! The website's look: near-black, off-white and colour only where it means
//! something.

use std::sync::Arc;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Theme, Vec2, Visuals,
};

pub const BG: Color32 = Color32::from_rgb(0x0A, 0x0A, 0x0A);
/// Text fields, sunk below the panels around them.
pub const FIELD: Color32 = Color32::from_rgb(0x0E, 0x0E, 0x0E);
pub const PANEL: Color32 = Color32::from_rgb(0x14, 0x14, 0x14);
pub const HOVER: Color32 = Color32::from_rgb(0x1F, 0x1F, 0x1F);
pub const LINE: Color32 = Color32::from_rgb(0x2A, 0x2A, 0x2A);
pub const EDGE: Color32 = Color32::from_rgb(0x4A, 0x4A, 0x48);
pub const TEXT: Color32 = Color32::from_rgb(0xF2, 0xF2, 0xEE);
/// Words that must stay readable over pictures.
pub const SOFT: Color32 = Color32::from_rgb(0xC9, 0xC9, 0xC4);
pub const MUTED: Color32 = Color32::from_rgb(0x9A, 0x9A, 0x95);
/// Notices that need reading, never decoration.
pub const NOTICE: Color32 = Color32::from_rgb(0xE8, 0xBE, 0x74);
/// Results and change. Checked for colour-blind separation against `BG` and
/// `PANEL`; still, always pair them with a word, sign or position.
pub const WIN: Color32 = Color32::from_rgb(0x3F, 0xB5, 0x8A);
pub const LOSS: Color32 = Color32::from_rgb(0xE0, 0x50, 0x4A);

pub const RADIUS: CornerRadius = CornerRadius::same(10);
/// Pictures and panels.
pub const CARD: CornerRadius = CornerRadius::same(14);
/// Buttons, which are always 32 high.
pub const PILL: CornerRadius = CornerRadius::same(16);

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
        style.spacing.button_padding = Vec2::new(14.0, 7.0);
        style.spacing.interact_size.y = 32.0;
        style.interaction.selectable_labels = false;

        let mut v = Visuals::dark();
        v.panel_fill = BG;
        v.window_fill = PANEL;
        v.window_stroke = Stroke::new(1.0, EDGE);
        v.extreme_bg_color = FIELD;
        v.override_text_color = Some(TEXT);
        v.selection.bg_fill = EDGE;
        v.selection.stroke = Stroke::new(1.0, TEXT);
        v.hyperlink_color = TEXT;
        for (state, fill, edge) in [
            (&mut v.widgets.noninteractive, PANEL, LINE),
            (&mut v.widgets.inactive, PANEL, EDGE),
            (&mut v.widgets.hovered, HOVER, MUTED),
            (&mut v.widgets.active, HOVER, TEXT),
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
