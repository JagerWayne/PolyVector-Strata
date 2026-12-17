#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod icons;
mod meshops;
mod model;
mod render;
mod theme;
mod tool_icons;
mod update;

use app::{PolyVectorApp, StartOptions};
use eframe::egui;
use std::path::PathBuf;

const WINDOW_TITLE: &str = concat!("PolyVector Strata ", env!("CARGO_PKG_VERSION"));
const DEFAULT_WINDOW_SIZE: [f32; 2] = [1580.0, 1030.0];

fn parse_args() -> StartOptions {
    let mut options = StartOptions::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--screenshot" {
            options.screenshot = args.next().map(PathBuf::from);
        } else if let Some(rest) = arg.strip_prefix("--screenshot=") {
            options.screenshot = Some(PathBuf::from(rest));
        } else if arg == "--demo" {
            options.demo = args.next();
        } else if arg == "--open-menu" {
            options.open_menu = args.next();
        } else if arg == "--dialog" {
            options.dialog = args.next();
        } else if arg == "--tool" {
            options.tool = args.next();
        } else if arg == "--analysis" {
            options.analysis = args.next();
        }
    }
    options
}

fn build_viewport(screenshot: bool) -> egui::ViewportBuilder {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(WINDOW_TITLE)
        .with_inner_size(DEFAULT_WINDOW_SIZE)
        .with_min_inner_size([900.0, 600.0]);
    if screenshot {
        viewport = viewport.with_active(false);
        #[cfg(target_os = "windows")]
        {
            viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
        }
    }
    viewport
}

fn main() -> eframe::Result {
    let start = parse_args();
    let is_screenshot = start.screenshot.is_some();

    let options = eframe::NativeOptions {
        viewport: build_viewport(is_screenshot),
        ..Default::default()
    };

    eframe::run_native(
        WINDOW_TITLE,
        options,
        Box::new(move |cc| Ok(Box::new(PolyVectorApp::new(cc, start.clone())))),
    )
}
