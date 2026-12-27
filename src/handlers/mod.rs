// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Tool controllers, one file per category. Each binds the engines in `devkit_core::tools` to an
//! API global declared in crates/ui/ui/api.
//!
//! Fast engines are called directly. Anything that waits for the network runs through
//! [`in_background`].

mod data;
mod design;
mod network;
mod security;
mod text;

use devkit_core::i18n::{tr, tr_message};
use devkit_ui::{AppWindow, Row, RowsResult, TextResult};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

pub fn bind(ui: &AppWindow) {
    network::bind(ui);
    security::bind(ui);
    data::bind(ui);
    text::bind(ui);
    design::bind(ui);
}

/// Run `work` on its own thread and hand the result to `done` on the UI thread. A panic in
/// `work` is reported as an error instead of leaving the screen busy forever.
fn in_background<T: Send + 'static>(
    ui: &slint::Weak<AppWindow>,
    work: impl FnOnce() -> Result<T, String> + Send + 'static,
    done: impl FnOnce(AppWindow, Result<T, String>) + Send + 'static,
) {
    let ui = ui.clone();
    std::thread::spawn(move || {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work))
            .unwrap_or_else(|_| Err("Something went wrong. Please try again.".into()));
        let _ = ui.upgrade_in_event_loop(move |ui| done(ui, result));
    });
}

fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}

/// A result with its label, which is translated.
fn row(label: &str, value: impl Into<SharedString>) -> Row {
    Row { label: tr(label).into(), value: value.into() }
}

/// An engine error in the user's language.
fn error(e: impl ToString) -> SharedString {
    tr_message(&e.to_string()).into()
}

/// Rows without the empty ones.
fn rows(list: Vec<Row>) -> ModelRc<Row> {
    model(list.into_iter().filter(|r| !r.value.is_empty()).collect())
}

fn rows_result<E: ToString>(result: Result<Vec<Row>, E>) -> RowsResult {
    match result {
        Ok(list) => RowsResult { rows: rows(list), error: SharedString::default() },
        Err(e) => RowsResult { rows: ModelRc::default(), error: error(e) },
    }
}

fn text_result<E: ToString>(result: Result<String, E>) -> TextResult {
    match result {
        Ok(text) => TextResult { text: text.into(), error: SharedString::default() },
        Err(e) => TextResult { text: SharedString::default(), error: error(e) },
    }
}

fn weak(ui: &AppWindow) -> slint::Weak<AppWindow> {
    ui.as_weak()
}
