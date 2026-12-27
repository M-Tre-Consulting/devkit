// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Writes the Material shapes used by the UI:
//! `cargo run -p devkit-core --example shapes crates/ui/ui/shapes`

use devkit_core::shapes::Shape;

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).expect("output folder"));
    for shape in Shape::ALL {
        std::fs::write(dir.join(format!("{}.svg", shape.name())), shape.svg()).expect("write shape");
    }
}
