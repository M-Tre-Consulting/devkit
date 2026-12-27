// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Tool list, search, Smart Paste, and what the app remembers.

use devkit_core::{catalog, smart_detect, storage};

use crate::{fail, Result};

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Tool {
    pub id: i32,
    pub title: String,
    pub summary: String,
    /// Index into network, security, data, text, design.
    pub category: i32,
}

impl From<&catalog::ToolDef> for Tool {
    fn from(t: &catalog::ToolDef) -> Self {
        Tool { id: t.id, title: t.title.into(), summary: t.description.into(), category: t.category.id() }
    }
}

/// A tool that can open some recognised text, with the text ready for it.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Suggestion {
    pub tool: Tool,
    pub kind: String,
    pub payload: String,
    /// Mode the tool starts in, for example decode instead of encode.
    pub mode: i32,
    pub score: u8,
}

#[uniffi::export]
pub fn all_tools() -> Vec<Tool> {
    catalog::TOOLS.iter().map(Tool::from).collect()
}

#[uniffi::export]
pub fn search_tools(query: String) -> Vec<Tool> {
    catalog::search(&query).into_iter().map(Tool::from).collect()
}

#[uniffi::export]
pub fn detect(text: String) -> Vec<Suggestion> {
    smart_detect::detect(text.trim())
        .into_iter()
        .filter_map(|s| {
            Some(Suggestion {
                tool: catalog::find(s.tool_id)?.into(),
                mode: smart_detect::start_mode(&s),
                kind: s.kind.into(),
                payload: s.payload,
                score: s.score,
            })
        })
        .collect()
}

/// Where favorites, recents and settings are kept. Call it before anything else.
#[uniffi::export]
pub fn set_storage_folder(path: String) {
    storage::init_storage_dir(path.into());
}

/// Settings shared with the Android app, so a backup made on one opens on the other.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Preferences {
    /// System, light, dark.
    pub theme: i32,
    pub hash_algorithm: i32,
    pub uuid_version: i32,
    pub timestamp_format: i32,
    pub welcome_seen: bool,
}

#[uniffi::export]
pub fn load_preferences() -> Preferences {
    Preferences {
        theme: storage::load_theme_mode(),
        hash_algorithm: storage::load_default_hash_algorithm(),
        uuid_version: storage::load_default_uuid_version(),
        timestamp_format: storage::load_default_timestamp_format(),
        welcome_seen: storage::load_has_seen_welcome(),
    }
}

#[uniffi::export]
pub fn save_preferences(p: Preferences) {
    storage::save_theme_mode(p.theme);
    storage::save_default_hash_algorithm(p.hash_algorithm);
    storage::save_default_uuid_version(p.uuid_version);
    storage::save_default_timestamp_format(p.timestamp_format);
    storage::save_has_seen_welcome(p.welcome_seen);
}

#[uniffi::export]
pub fn load_favorites() -> Vec<i32> {
    storage::load_favorites()
}

#[uniffi::export]
pub fn save_favorites(ids: Vec<i32>) {
    storage::save_favorites(&ids);
}

#[uniffi::export]
pub fn load_recents() -> Vec<i32> {
    storage::load_recents()
}

/// Returns the new list.
#[uniffi::export]
pub fn record_opened(tool: i32) -> Vec<i32> {
    storage::record_tool_opened(tool)
}

#[uniffi::export]
pub fn clear_recents() {
    storage::clear_recents();
}

#[uniffi::export]
pub fn export_backup() -> String {
    storage::export_backup()
}

#[uniffi::export]
pub fn import_backup(text: String) -> Result<()> {
    storage::import_backup(&text).map_err(|_| fail("This is not a DevKit backup"))
}
