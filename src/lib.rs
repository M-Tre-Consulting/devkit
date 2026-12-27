// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! DevKit application: connects the engines in `devkit-core` to the interface in `devkit-ui`.
//!
//! - [`shell`]: navigation, lists, search, Smart Paste, settings
//! - [`handlers`]: one file per tool category, binding engines to the UI's API globals
//! - [`android`]: Android entry point

#[cfg(target_os = "android")]
mod android;
mod handlers;
mod shell;

use slint::ComponentHandle;

/// Create the window with everything connected.
pub fn create_window() -> Result<devkit_ui::AppWindow, slint::PlatformError> {
    let ui = devkit_ui::AppWindow::new()?;
    shell::bind(&ui);
    handlers::bind(&ui);
    Ok(ui)
}

/// Desktop entry point, for development.
///
/// `DEVKIT_START_TOOL=<id>` and `DEVKIT_START_TAB=<0..3>` open a screen directly.
pub fn run() -> Result<(), slint::PlatformError> {
    let ui = create_window()?;
    let env = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<i32>().ok());
    let app = ui.global::<devkit_ui::App>();
    if let Some(tab) = env("DEVKIT_START_TAB") {
        app.invoke_switch_tab(tab);
    }
    if let Some(tool) = env("DEVKIT_START_TOOL") {
        app.invoke_open_tool(tool);
    }
    ui.run()
}
