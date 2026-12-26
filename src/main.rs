#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod engine;
mod model;
mod storage;
mod ui;
mod win32;

use cpui::{Appearance, Locale, Options};

use crate::model::profile::ThemeChoice;
use crate::ui::AutoClickerApp;
use crate::ui::icon::build_app_icon;
use crate::ui::theme::build_themes;

fn main() -> Result<(), cpui::Error> {
    win32::dpi::enable_per_monitor_dpi_awareness();

    let (app, initial_config) = AutoClickerApp::new();
    let appearance = match initial_config.theme {
        ThemeChoice::System => Appearance::System,
        ThemeChoice::Light => Appearance::Light,
        ThemeChoice::Dark => Appearance::Dark,
    };
    let (light_theme, dark_theme) = build_themes();

    let mut options = Options::new("AutoClicker · 鼠标键盘自动点击器")
        .size(960, 660)
        .min_size(800, 560)
        .centered()
        .always_on_top(initial_config.always_on_top)
        .appearance(appearance)
        .themes(light_theme, dark_theme)
        .locale(Locale::zh_cn());
    options.icon = build_app_icon();

    cpui::run(options, app)
}
