// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Tool engines, grouped by the same categories the UI shows.
//!
//! Every engine is plain Rust: input values in, `Result` out, no UI types. That keeps them
//! unit-testable with `cargo test -p devkit-core`.

pub mod data;
pub mod design;
pub mod network;
pub mod security;
pub mod text;
