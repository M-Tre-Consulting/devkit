// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

fn main() {
    // The style only affects `std-widgets`, which the app uses for the system colour scheme.
    let config = slint_build::CompilerConfiguration::new().with_style("material".into());
    slint_build::compile_with_config("ui/app.slint", config).expect("Slint markup");
}
