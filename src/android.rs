// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Android entry point.

use devkit_core::storage;
use devkit_platform as platform;
use slint::ComponentHandle;

#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    if let Some(path) = app.internal_data_path() {
        storage::init_storage_dir(path);
    }
    // SAFETY: both pointers come from the running NativeActivity and stay valid for its lifetime.
    unsafe { platform::init(app.vm_as_ptr(), app.activity_as_ptr()) };
    platform::configure_window_soft_input_mode();
    let status_bar = platform::query_status_bar_inset();
    let navigation_bar = platform::query_navigation_bar_inset();

    slint::android::init(app).expect("Slint Android backend");

    // The renderer has to be chosen before the window exists. Slint tries Vulkan first and falls
    // back to OpenGL ES, so only OpenGL ES needs a request.
    let api = platform::resolve_graphics_api(storage::load_graphics_backend());
    if api == platform::GraphicsApi::OpenGlEs {
        if let Err(e) = slint::BackendSelector::new().require_opengl_es().select() {
            eprintln!("DevKit: could not request OpenGL ES ({e}); using the default renderer");
        }
    }

    let ui = crate::create_window().expect("create main window");
    ui.set_fallback_inset_top(status_bar);
    ui.set_fallback_inset_bottom(navigation_bar);
    platform::apply_refresh_rate_setting(storage::load_high_refresh_rate());
    if let Some(tool) = platform::launch_tool() {
        ui.global::<devkit_ui::App>().invoke_open_tool(tool);
    }
    ui.run().expect("run event loop");
}
