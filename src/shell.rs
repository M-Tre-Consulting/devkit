// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Navigation, tool lists, search, Smart Paste and settings: everything behind the `App` global.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use devkit_core::catalog::{self, Category, ToolDef};
use devkit_core::i18n::{self, tr, tr_message, trf};
use devkit_core::navigation::{AppMode, BackNavigationOutcome, NavigationState};
use devkit_core::smart_detect::{self, Suggestion};
use devkit_core::{shapes, storage, theme};
use devkit_platform as platform;
use devkit_ui::{App, AppWindow, NetworkApi, SmartSuggestion, Theme, ToolInfo, ToolSection};
use slint::{ComponentHandle, Global, Model, ModelRc, Timer, TimerMode, VecModel};

/// Lists are long-lived models updated in place, so changing one row never rebuilds the others.
struct Shell {
    ui: slint::Weak<AppWindow>,
    nav: RefCell<NavigationState>,
    sections: Vec<(Category, Rc<VecModel<ToolInfo>>)>,
    results: Rc<VecModel<ToolInfo>>,
    favorites: Rc<VecModel<ToolInfo>>,
    recents: Rc<VecModel<ToolInfo>>,
    suggestions: RefCell<Vec<Suggestion>>,
    toast_timer: Timer,
    settle_timer: Timer,
    opened: Cell<i32>,
}

pub fn bind(ui: &AppWindow) {
    let shell = Rc::new(Shell {
        ui: ui.as_weak(),
        nav: RefCell::new(NavigationState::new()),
        sections: Category::ALL.map(|c| (c, Rc::default())).to_vec(),
        results: Rc::default(),
        favorites: Rc::default(),
        recents: Rc::default(),
        suggestions: RefCell::default(),
        toast_timer: Timer::default(),
        settle_timer: Timer::default(),
        opened: Cell::new(0),
    });
    let app = ui.global::<App>();

    let sections: Vec<ToolSection> = shell
        .sections
        .iter()
        .map(|(c, tools)| ToolSection { category: c.id(), tools: tools.clone().into() })
        .collect();
    app.set_sections(ModelRc::new(VecModel::from(sections)));
    app.set_results(shell.results.clone().into());
    app.set_favorites(shell.favorites.clone().into());
    app.set_recents(shell.recents.clone().into());
    app.set_version(env!("CARGO_PKG_VERSION").into());
    app.set_welcome_open(!storage::load_has_seen_welcome());
    let weak = ui.as_weak();
    app.on_dark_changed(move |dark| {
        let done = platform::set_dark_status_icons(!dark);
        if let Some(ui) = weak.upgrade() {
            ui.global::<App>().set_status_scrim(!done && !dark);
        }
    });
    app.on_loading_shape(|ms| shapes::loading_indicator(ms).into());

    load_language(ui);
    load_settings(ui);
    app.invoke_dark_changed(Theme::get(ui).get_dark());
    refresh_lists(ui, &shell);
    sync_shortcuts();
    bind_navigation(&app, &shell);
    bind_search(&app, &shell);
    bind_settings(&app, &shell);

    let s = shell.clone();
    app.on_copy(move |text| s.copy(&text));
    let s = shell.clone();
    app.on_copy_list(move |items| s.copy(&items.iter().map(|i| i.to_string()).collect::<Vec<_>>().join("\n")));
    let s = shell.clone();
    app.on_paste(move || {
        let text = platform::read_clipboard().unwrap_or_default();
        if text.is_empty() {
            s.toast("The clipboard is empty");
        }
        text.into()
    });
}

impl Shell {
    fn with_ui(&self, f: impl FnOnce(&AppWindow, App<'_>)) {
        if let Some(ui) = self.ui.upgrade() {
            f(&ui, ui.global::<App>());
        }
    }

    fn toast(&self, text: &str) {
        self.with_ui(|ui, app| {
            app.set_toast(tr_message(text).into());
            let weak = ui.as_weak();
            self.toast_timer.start(TimerMode::SingleShot, Duration::from_millis(2600), move || {
                if let Some(ui) = weak.upgrade() {
                    ui.global::<App>().set_toast("".into());
                }
            });
        });
    }

    fn copy(&self, text: &str) {
        if text.is_empty() {
            return;
        }
        platform::haptic_tap();
        match platform::copy_to_clipboard(text) {
            // Android 13 and later show their own confirmation.
            Ok(()) if platform::system_confirms_copy() => {}
            Ok(()) => self.toast("Copied"),
            Err(e) => self.toast(&e),
        }
    }

    fn open_tool(&self, id: i32, prefill: Option<(&str, i32)>) {
        let Some(tool) = catalog::find(id) else { return };
        self.with_ui(|ui, app| {
            platform::haptic_tap();
            self.nav.borrow_mut().open_tool(id);
            self.opened.set(id);
            match prefill {
                Some((text, mode)) => {
                    app.set_prefill_text(text.into());
                    app.set_prefill_mode(mode);
                    app.set_prefill_seq(app.get_prefill_seq() + 1);
                    app.set_prefill_tool(id);
                }
                // An old prefill must not be applied again the next time the tool opens.
                None => app.set_prefill_tool(0),
            }
            app.set_tool(tool_info(tool, &storage::load_favorites()));
            ui.set_loaded_tool(id);
            app.set_about_open(false);
            app.set_tool_open(true);
            // Disk writes and list updates wait until the transition is over.
            let weak = self.ui.clone();
            let recents = self.recents.clone();
            self.settle_timer.start(TimerMode::SingleShot, Duration::from_millis(450), move || {
                storage::record_tool_opened(id);
                if weak.upgrade().is_some() {
                    sync_model(&recents, tool_infos(storage::load_recents()));
                }
            });
        });
    }

    /// Returns false when the app should close.
    fn back(&self) -> bool {
        let mut handled = true;
        self.with_ui(|_, app| {
            if app.get_welcome_open() {
                handled = false;
                return;
            }
            // Leaving a search comes before leaving Home.
            let searching = !app.get_query().is_empty() || app.get_filter() >= 0 || app.get_suggestions().row_count() > 0;
            let nav = self.nav.borrow();
            if searching && !nav.modal_open && nav.active_tool == 0 && nav.current_mode == AppMode::Home {
                drop(nav);
                app.set_filter(-1);
                app.invoke_clear_search();
                return;
            }
            drop(nav);
            match self.nav.borrow_mut().handle_back() {
                BackNavigationOutcome::DismissModal => app.set_about_open(false),
                BackNavigationOutcome::CloseTool { return_to } => {
                    app.set_tool_open(false);
                    app.set_tab(return_to.id());
                }
                BackNavigationOutcome::NavigateToHome => app.set_tab(AppMode::Home.id()),
                BackNavigationOutcome::ExitApp => handled = false,
            }
        });
        handled
    }

    fn set_suggestions(&self, app: &App<'_>, list: Vec<Suggestion>, source: &str) {
        let rows: Vec<SmartSuggestion> = list
            .iter()
            .filter_map(|s| {
                let tool = catalog::find(s.tool_id)?;
                Some(SmartSuggestion {
                    tool_id: s.tool_id,
                    category: tool.category.id(),
                    title: tr(tool.title).into(),
                    kind: tr(s.kind).into(),
                })
            })
            .collect();
        *self.suggestions.borrow_mut() = list;
        app.set_suggestions(ModelRc::new(VecModel::from(rows)));
        app.set_suggestion_source(source.into());
    }
}

fn bind_navigation(app: &App<'_>, shell: &Rc<Shell>) {
    let s = shell.clone();
    app.on_switch_tab(move |tab| {
        s.with_ui(|_, app| {
            if app.get_tab() != tab {
                platform::haptic_tap();
            }
            let mode = AppMode::from_id(tab);
            s.nav.borrow_mut().switch_mode(mode);
            app.set_tab(mode.id());
        })
    });
    let s = shell.clone();
    app.on_open_tool(move |id| s.open_tool(id, None));
    let s = shell.clone();
    app.on_open_tool_with(move |id, text| s.open_tool(id, Some((&text, 0))));
    let s = shell.clone();
    app.on_back(move || s.back());
    let s = shell.clone();
    app.on_open_about(move || {
        s.nav.borrow_mut().open_modal();
        s.with_ui(|_, app| app.set_about_open(true));
    });
    let s = shell.clone();
    app.on_finish_welcome(move || {
        storage::save_has_seen_welcome(true);
        s.with_ui(|_, app| app.set_welcome_open(false));
    });
    let s = shell.clone();
    app.on_toggle_favorite(move |id| {
        platform::haptic_tap();
        storage::toggle_favorite(id);
        s.with_ui(|ui, app| {
            refresh_lists(ui, &s);
            sync_shortcuts();
            if let Some(tool) = catalog::find(s.opened.get()) {
                app.set_tool(tool_info(tool, &storage::load_favorites()));
            }
        });
    });
    let s = shell.clone();
    app.on_clear_recents(move || {
        storage::clear_recents();
        s.with_ui(|ui, _| refresh_lists(ui, &s));
    });
    let s = shell.clone();
    app.on_clear_favorites(move || {
        storage::clear_favorites();
        sync_shortcuts();
        s.with_ui(|ui, _| refresh_lists(ui, &s));
    });
}

fn bind_search(app: &App<'_>, shell: &Rc<Shell>) {
    let s = shell.clone();
    app.on_search(move |text| {
        s.with_ui(|_, app| {
            refresh_results(&app, &s);
            // Data typed or pasted here (a token, a URL) is routed like Smart Paste, but only
            // confident matches are shown, so ordinary searches stay uncluttered.
            let found = if text.trim().chars().count() >= 4 {
                smart_detect::detect(&text).into_iter().filter(|s| s.score >= 70).collect()
            } else {
                Vec::new()
            };
            s.set_suggestions(&app, found, "");
        })
    });
    let s = shell.clone();
    app.on_clear_search(move || {
        s.with_ui(|_, app| {
            app.set_query("".into());
            s.set_suggestions(&app, Vec::new(), "");
            refresh_results(&app, &s);
        })
    });
    let s = shell.clone();
    app.on_set_filter(move |filter| {
        platform::haptic_tap();
        s.with_ui(|_, app| {
            app.set_filter(filter);
            refresh_results(&app, &s);
        })
    });
    let s = shell.clone();
    app.on_smart_paste(move || {
        platform::haptic_tap();
        s.with_ui(|_, app| {
            let clip = platform::read_clipboard().unwrap_or_default();
            let clip = clip.trim();
            let found = smart_detect::detect(clip);
            if found.is_empty() {
                s.set_suggestions(&app, Vec::new(), "");
                s.toast("Copy something first, then tap Smart Paste");
                return;
            }
            let count = clip.chars().count();
            let source = if count == 1 { tr("1 character").into() } else { trf("{} characters", &[&count]) };
            s.set_suggestions(&app, found, &source);
        })
    });
    let s = shell.clone();
    app.on_open_suggestion(move |tool_id| {
        let picked = s.suggestions.borrow().iter().find(|x| x.tool_id == tool_id).cloned();
        let Some(picked) = picked else { return };
        s.open_tool(tool_id, Some((&picked.payload, prefill_mode(&picked))));
        // Home is back to normal when the user returns.
        s.with_ui(|_, app| app.invoke_clear_search());
    });
}

fn bind_settings(app: &App<'_>, shell: &Rc<Shell>) {
    let s = shell.clone();
    app.on_set_theme_mode(move |mode| {
        platform::haptic_tap();
        storage::save_theme_mode(mode);
        s.with_ui(|ui, _| load_theme(ui));
    });
    let s = shell.clone();
    app.on_set_pure_black(move |on| {
        platform::haptic_tap();
        storage::save_pure_black(on);
        s.with_ui(|ui, _| load_theme(ui));
    });
    let s = shell.clone();
    app.on_set_dynamic_color(move |on| {
        platform::haptic_tap();
        storage::save_dynamic_color(on);
        s.with_ui(|ui, _| load_theme(ui));
    });
    let s = shell.clone();
    app.on_set_language(move |language| {
        platform::haptic_tap();
        storage::save_language(language);
        s.with_ui(|ui, _| {
            load_language(ui);
            refresh_lists(ui, &s);
            // Results on screen are in the old language.
            ui.set_loaded_tool(0);
            ui.global::<NetworkApi>().invoke_refresh_network();
        });
        sync_shortcuts();
    });
    app.on_set_nav_pill(|on| {
        platform::haptic_tap();
        storage::save_nav_pill(on);
    });
    app.on_set_hash_algorithm(storage::save_default_hash_algorithm);
    app.on_set_uuid_version(storage::save_default_uuid_version);
    app.on_set_timestamp_format(storage::save_default_timestamp_format);
    let s = shell.clone();
    app.on_set_graphics_backend(move |value| {
        storage::save_graphics_backend(value);
        s.toast("Restart DevKit to use this renderer");
    });
    app.on_set_peak_refresh(|on| {
        platform::haptic_tap();
        storage::save_high_refresh_rate(on);
        platform::apply_refresh_rate_setting(on);
    });
    let s = shell.clone();
    app.on_export_backup(move || match platform::copy_to_clipboard(&storage::export_backup()) {
        Ok(()) => s.toast("Settings and favorites copied as JSON"),
        Err(e) => s.toast(&e),
    });
    let s = shell.clone();
    app.on_import_backup(move || {
        match storage::import_backup(&platform::read_clipboard().unwrap_or_default()) {
            Ok(()) => {
                s.with_ui(|ui, _| {
                    load_language(ui);
                    load_settings(ui);
                    refresh_lists(ui, &s);
                    sync_shortcuts();
                });
                s.toast("Settings and favorites restored");
            }
            Err(e) => s.toast(&e),
        }
    });
}

fn load_settings(ui: &AppWindow) {
    load_theme(ui);
    let app = ui.global::<App>();
    app.set_hash_algorithm(storage::load_default_hash_algorithm());
    app.set_uuid_version(storage::load_default_uuid_version());
    app.set_timestamp_format(storage::load_default_timestamp_format());
    app.set_graphics_backend(storage::load_graphics_backend());
    app.set_nav_pill(storage::load_nav_pill());
    app.set_peak_refresh(storage::load_high_refresh_rate());
    app.set_active_renderer(if cfg!(target_os = "android") {
        platform::resolve_graphics_api(storage::load_graphics_backend()).label().into()
    } else {
        "desktop default".into()
    });
}

/// Apply the language setting to the markup and to text from Rust.
fn load_language(ui: &AppWindow) {
    let setting = storage::load_language();
    ui.global::<App>().set_language(setting);
    let code = i18n::select(&match setting {
        0 => platform::system_language(),
        1 => "en".into(),
        n => i18n::LANGUAGES[n as usize - 2].0.into(),
    });
    if let Err(e) = slint::select_bundled_translation(code) {
        eprintln!("DevKit: no interface translation for {code}: {e}");
    }
}

/// Offer the first favorites as launcher shortcuts. Runs on its own thread because it talks to
/// a system service.
fn sync_shortcuts() {
    // Launchers show about this many.
    const COUNT: usize = 4;
    std::thread::spawn(|| {
        let tools: Vec<(i32, String)> = storage::load_favorites()
            .into_iter()
            .filter_map(catalog::find)
            .take(COUNT)
            .map(|t| (t.id, tr(t.title).to_string()))
            .collect();
        platform::set_shortcuts(&tools);
    });
}

fn load_theme(ui: &AppWindow) {
    let ui_theme = Theme::get(ui);
    let accent = platform::system_accent();
    let (dynamic, black) = (storage::load_dynamic_color(), storage::load_pure_black());
    let seed = accent.filter(|_| dynamic);
    ui_theme.set_mode(storage::load_theme_mode());
    ui_theme.set_pure_black(black);
    ui_theme.set_dynamic(dynamic);
    ui_theme.set_has_dynamic(accent.is_some());
    ui_theme.set_light_scheme(ui_scheme(&theme::scheme(seed, false, false)));
    ui_theme.set_dark_scheme(ui_scheme(&theme::scheme(seed, true, black)));
}

fn ui_scheme(s: &theme::Scheme) -> devkit_ui::Scheme {
    let c = |rgb: u32| slint::Color::from_argb_encoded(0xFF00_0000 | rgb);
    let accent = |a: &theme::Accent| devkit_ui::Accent {
        color: c(a.color),
        container: c(a.container),
        on_container: c(a.on_container),
    };
    devkit_ui::Scheme {
        surface: c(s.surface),
        surface_container_low: c(s.surface_container_low),
        surface_container: c(s.surface_container),
        surface_container_high: c(s.surface_container_high),
        surface_container_highest: c(s.surface_container_highest),
        surface_bright: c(s.surface_bright),
        on_surface: c(s.on_surface),
        on_surface_variant: c(s.on_surface_variant),
        outline: c(s.outline),
        outline_variant: c(s.outline_variant),
        inverse_surface: c(s.inverse_surface),
        inverse_on_surface: c(s.inverse_on_surface),
        primary: c(s.primary),
        on_primary: c(s.on_primary),
        primary_container: c(s.primary_container),
        on_primary_container: c(s.on_primary_container),
        secondary: c(s.secondary),
        secondary_container: c(s.secondary_container),
        on_secondary_container: c(s.on_secondary_container),
        tertiary_container: c(s.tertiary_container),
        on_tertiary_container: c(s.on_tertiary_container),
        error: c(s.error),
        error_container: c(s.error_container),
        on_error_container: c(s.on_error_container),
        success: accent(&s.success),
        warning: accent(&s.warning),
        categories: ModelRc::new(VecModel::from(s.categories.iter().map(accent).collect::<Vec<_>>())),
    }
}

fn tool_info(tool: &ToolDef, favorites: &[i32]) -> ToolInfo {
    ToolInfo {
        id: tool.id,
        title: tr(tool.title).into(),
        description: tr(tool.description).into(),
        category: tool.category.id(),
        is_favorite: favorites.contains(&tool.id),
    }
}

fn tool_infos(ids: Vec<i32>) -> Vec<ToolInfo> {
    let favorites = storage::load_favorites();
    ids.into_iter().filter_map(catalog::find).map(|t| tool_info(t, &favorites)).collect()
}

fn refresh_lists(ui: &AppWindow, shell: &Shell) {
    let favorites = storage::load_favorites();
    for (category, model) in &shell.sections {
        sync_model(model, catalog::in_category(*category).map(|t| tool_info(t, &favorites)).collect());
    }
    sync_model(&shell.favorites, tool_infos(favorites));
    sync_model(&shell.recents, tool_infos(storage::load_recents()));
    refresh_results(&ui.global::<App>(), shell);
}

fn refresh_results(app: &App<'_>, shell: &Shell) {
    let (query, filter) = (app.get_query(), Category::from_id(app.get_filter()));
    let favorites = storage::load_favorites();
    let rows = if query.trim().is_empty() && filter.is_none() {
        Vec::new() // Home shows the sections instead.
    } else {
        catalog::search(&query)
            .into_iter()
            .filter(|t| filter.is_none_or(|c| t.category == c))
            .map(|t| tool_info(t, &favorites))
            .collect()
    };
    sync_model(&shell.results, rows);
}

/// Bring `model` to `rows` touching only what changed.
fn sync_model(model: &VecModel<ToolInfo>, rows: Vec<ToolInfo>) {
    let old: Vec<i32> = model.iter().map(|t| t.id).collect();
    let new: Vec<i32> = rows.iter().map(|t| t.id).collect();
    let without = |ids: &[i32], i: usize| [&ids[..i], &ids[i + 1..]].concat();
    if old.len() == new.len() + 1 {
        if let Some(i) = (0..old.len()).find(|&i| without(&old, i) == new) {
            model.remove(i);
        }
    } else if new.len() == old.len() + 1 {
        if let Some(i) = (0..new.len()).find(|&i| without(&new, i) == old) {
            model.insert(i, rows[i].clone());
        }
    }
    if model.iter().map(|t| t.id).eq(new) {
        for (i, row) in rows.into_iter().enumerate() {
            if model.row_data(i).as_ref() != Some(&row) {
                model.set_row_data(i, row);
            }
        }
    } else {
        model.set_vec(rows);
    }
}

/// Mode in which a tool starts for a suggestion.
fn prefill_mode(s: &Suggestion) -> i32 {
    match s.tool_id {
        3 | 25 => 1,                          // Base64, Text Encoder: decode
        7 if s.kind.starts_with("YAML") => 1, // YAML to JSON
        10 if s.kind == "Markup" => 2,        // Formatter: XML
        17 if s.kind == "cURL command" => 1,  // HTTP Client: import
        _ => 0,
    }
}
