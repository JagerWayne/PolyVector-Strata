use eframe::egui::{self, Color32, FontFamily, FontId};

// Original light palette recorded from FUN_140434e50 / FUN_140455950.
// Per the owner's request the whole template is now a dark theme.
pub const BG_PANEL: Color32 = Color32::from_rgb(0x15, 0x19, 0x22);
pub const BG_SURFACE: Color32 = Color32::from_rgb(0x1C, 0x22, 0x30);
pub const BG_VIEWPORT: Color32 = Color32::from_rgb(0x07, 0x0B, 0x14);
pub const BG_TILE: Color32 = Color32::from_rgb(0x22, 0x29, 0x38);
pub const BG_HOVER: Color32 = Color32::from_rgb(0x2A, 0x33, 0x46);
pub const BG_HOVER_LIGHT: Color32 = Color32::from_rgb(0x33, 0x3E, 0x54);
pub const BORDER_DARK: Color32 = Color32::from_rgb(0x31, 0x3A, 0x4D);
pub const BORDER_LIGHT: Color32 = Color32::from_rgb(0x4A, 0x58, 0x72);
pub const TEXT_DARK: Color32 = Color32::from_rgb(0xE4, 0xE9, 0xF2);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(0x97, 0xA3, 0xB8);
pub const TEXT_DISABLED: Color32 = Color32::from_rgb(0x5F, 0x6B, 0x80);
pub const TEXT_WHITE: Color32 = Color32::from_rgb(0xF5, 0xF8, 0xFF);
pub const MENU_ITEM_SELECTED_BG: Color32 = Color32::from_rgb(0x33, 0x40, 0x5A);
pub const TOOLTIP_BG: Color32 = Color32::from_rgb(0x1F, 0x27, 0x36);
pub const TOOLTIP_BORDER: Color32 = Color32::from_rgb(0x4C, 0x5A, 0x73);
pub const ABOUT_BUTTON_BG: Color32 = Color32::from_rgb(0x2B, 0x5C, 0x8A);
pub const ABOUT_BUTTON_HOVER: Color32 = Color32::from_rgb(0x3A, 0x73, 0xA8);
pub const ABOUT_BUTTON_BORDER: Color32 = Color32::from_rgb(0x5B, 0x8F, 0xBF);
pub const TOOLBAR_ACTIVE_BG: Color32 = Color32::from_rgb(0x2B, 0x38, 0x50);
pub const ACCENT: Color32 = Color32::from_rgb(0x7F, 0xA6, 0xFF);
pub const BG_INPUT: Color32 = Color32::from_rgb(0x0F, 0x13, 0x1C);
pub const ERROR_TEXT: Color32 = Color32::from_rgb(0xFF, 0x8A, 0x8A);

// Layout constants: measured on the 2x capture or read from construction code.
// FUN_140395d30 / FUN_1402b95a0 / FUN_1402b98a0 / FUN_1402becd0.
pub const MENU_BAR_HEIGHT: f32 = 20.0;
pub const TOOLBAR_WIDTH: f32 = 71.0;
pub const TOOL_BUTTON_SIZE: f32 = 64.0;
pub const TOOLBAR_SEPARATOR_WIDTH: f32 = 44.0;
pub const TILE_WIDTH: f32 = 140.0;
pub const TILE_HEIGHT: f32 = 102.0;
pub const TILE_GAP: f32 = 12.0;
pub const START_DIALOG_WIDTH: f32 = 444.0;
pub const START_DIALOG_HEIGHT: f32 = 216.0;
pub const ABOUT_DIALOG_WIDTH: f32 = 506.0;
pub const ABOUT_DIALOG_HEIGHT: f32 = 554.0;
pub const ABOUT_CLOSE_BUTTON_SIZE: [f32; 2] = [92.0, 21.0];
// QMenu::item { padding: 5px 10px; } with 12px Arial (about 14px line box).
pub const MENU_ITEM_PAD_X: f32 = 10.0;
pub const MENU_ITEM_ROW_HEIGHT: f32 = 24.0;
pub const RIGHT_PANEL_WIDTH: f32 = 200.0;

// Workspace defaults from FUN_140455950 (0x140455950), with getters
// FUN_1404549e0 / 1404549f0 / 140454a50 / 1404552e0 and keys in FUN_14045dbf0.
pub const DEFAULT_SHOW_GRID: bool = true;
pub const DEFAULT_SHOW_PRINTER_BED: bool = true;
pub const DEFAULT_ORTHO: bool = false;
pub const DEFAULT_TRANSPARENT_TARGET: bool = true;
pub const DEFAULT_WIREFRAME_WIDTH: f32 = 1.0;
// FUN_140455950 writes a zero dword at +0xc, so free rotate is off by default.
pub const DEFAULT_ENABLE_FREE_ROTATE: bool = false;
pub const DEFAULT_ACTIVE_SHADER: &str = "//PHONG";
// FUN_14045b2e0: 0 = legacy navigation mode, 1 = alternate navigation mode.
// Recorded for the GUI-only preview; no navigation-mode or transform-scale widget exists yet.
#[allow(dead_code)]
pub const DEFAULT_NAVIGATION_MODE: u32 = 1;
#[allow(dead_code)]
pub const DEFAULT_ENABLE_UNIFORM_SCALE: bool = true;

pub const FONT_SIZE_MENU: f32 = 12.0;
pub const FONT_SIZE_TOOL_LABEL: f32 = 11.0;
pub const FONT_SIZE_TILE_LABEL: f32 = 14.0;
pub const FONT_SIZE_TILE_ICON_LABEL: f32 = 15.0;

pub fn font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn bold_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let default_prop = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let mut bold_chain: Vec<String> = Vec::new();
    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/arialbd.ttf") {
        fonts.font_data.insert(
            "arial_bold".to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(bytes)),
        );
        bold_chain.push("arial_bold".to_owned());
    }
    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/arial.ttf") {
        fonts.font_data.insert(
            "arial".to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(bytes)),
        );
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "arial".to_owned());
    }
    bold_chain.extend(default_prop);
    if !bold_chain.is_empty() {
        fonts
            .families
            .insert(FontFamily::Name("bold".into()), bold_chain);
    }

    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_PANEL;
    visuals.window_fill = BG_PANEL;
    visuals.window_stroke = egui::Stroke::new(1.0, BORDER_DARK);
    visuals.window_corner_radius = egui::CornerRadius::same(0);
    visuals.extreme_bg_color = BG_INPUT;
    visuals.faint_bg_color = BG_SURFACE;
    visuals.override_text_color = Some(TEXT_DARK);
    visuals.hyperlink_color = ACCENT;
    visuals.widgets.noninteractive.bg_fill = BG_PANEL;
    visuals.widgets.noninteractive.weak_bg_fill = BG_PANEL;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, BORDER_DARK);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, TEXT_DARK);
    visuals.widgets.inactive.bg_fill = BG_SURFACE;
    visuals.widgets.inactive.weak_bg_fill = BG_SURFACE;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, BORDER_DARK);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, TEXT_DARK);
    visuals.widgets.hovered.bg_fill = BG_HOVER_LIGHT;
    visuals.widgets.hovered.weak_bg_fill = BG_HOVER_LIGHT;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, BORDER_LIGHT);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0, TEXT_WHITE);
    visuals.widgets.active.bg_fill = BG_HOVER;
    visuals.widgets.active.weak_bg_fill = BG_HOVER;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, ACCENT);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0, TEXT_WHITE);
    visuals.selection.bg_fill = Color32::from_rgb(0x3A, 0x55, 0x8C);
    visuals.selection.stroke = egui::Stroke::new(1.0, TEXT_WHITE);
    ctx.set_visuals(visuals);

    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = egui::vec2(0.0, 0.0);
        style.spacing.button_padding = egui::vec2(8.0, 4.0);
        style.spacing.window_margin = egui::Margin::same(12);
        style.spacing.slider_width = 132.0;
        style.spacing.interact_size.y = 20.0;
        style.visuals.window_shadow = egui::Shadow::NONE;
        style.visuals.popup_shadow = egui::Shadow::NONE;
    });
}
