//! The Appearance category of the settings screen: the theme, layout and zoom,
//! whether the timeline shows read receipts and typing notices, and scrolling behavior.

use makepad_widgets::*;

use crate::{
    app::AppState,
    i18n::{self, Language, LanguageGlobal, tr},
    settings::{is_settings_screen_shown, update_toggle_description, app_preferences::{AppPreferences, AppPreferencesAction, AppPreferencesGlobal, Appearance, AppearanceGlobal, UiZoom, ViewModeOverride, set_appearance}, text_rendering::{is_simpler_text_rendering_enabled, set_simpler_text_rendering}},
    shared::popup_list::{enqueue_popup_notification, PopupKind},
};

fn ui_zoom_description() -> &'static str {
    if cfg!(target_vendor = "apple") {
        tr(
            "Scales the entire UI uniformly.<br>'Cmd⌘ + +/-' zooms in or out, 'Cmd⌘ + 0' resets zoom",
            "等比缩放整个界面。<br>按“Cmd⌘ + +/-”放大或缩小，按“Cmd⌘ + 0”重置缩放",
        )
    } else {
        tr(
            "Scales the entire UI uniformly.<br>'Ctrl + +/-' zooms in or out, 'Ctrl + 0' resets zoom.",
            "等比缩放整个界面。<br>按“Ctrl + +/-”放大或缩小，按“Ctrl + 0”重置缩放。",
        )
    }
}

fn appearance_description(appearance: Appearance) -> &'static str {
    match appearance {
        Appearance::Auto => tr(
            "Currently: Robrix matches your system's light or dark appearance.",
            "当前：Robrix 会跟随系统的浅色或深色外观。",
        ),
        Appearance::Light => tr(
            "Currently: Robrix always uses the light theme.",
            "当前：Robrix 始终使用浅色主题。",
        ),
        Appearance::Dark => tr(
            "Currently: Robrix always uses the dark theme.",
            "当前：Robrix 始终使用深色主题。",
        ),
    }
}

fn language_description(language: Language) -> String {
    let active = i18n::active();
    let resolved = language.resolve();
    let base = match language {
        Language::Auto => {
            if i18n::is_zh() {
                format!("当前设置：跟随系统语言（检测为 {}）。", resolved.display_name())
            } else {
                format!("Currently: follows system language (detected: {}).", resolved.display_name())
            }
        }
        Language::English => tr(
            "Currently: English.",
            "当前设置：English。",
        ).to_string(),
        Language::SimplifiedChinese => tr(
            "Currently: Simplified Chinese (简体中文).",
            "当前设置：简体中文。",
        ).to_string(),
    };
    if resolved != active {
        format!(
            "{base}<br>{}",
            tr(
                "Restart Robrix to apply the new language. / 请重启 Robrix 以应用新语言。",
                "请重启 Robrix 以应用新语言。 / Restart Robrix to apply the new language.",
            )
        )
    } else {
        base
    }
}

fn view_mode_description(view_mode: ViewModeOverride) -> &'static str {
    match view_mode {
        ViewModeOverride::Automatic => tr(
            "Currently: Robrix adapts its layout to the window's width.",
            "当前：Robrix 会根据窗口宽度自动调整布局。",
        ),
        ViewModeOverride::ForceWide => tr(
            "Currently: Robrix always uses the wide (desktop) layout.",
            "当前：Robrix 始终使用宽屏（桌面）布局。",
        ),
        ViewModeOverride::ForceNarrow => tr(
            "Currently: Robrix always uses the narrow (mobile) layout.",
            "当前：Robrix 始终使用窄屏（移动）布局。",
        ),
    }
}

// The descriptions beneath each on/off toggle, as `(on, off)` pairs.
fn show_read_receipts_desc() -> (&'static str, &'static str) {
    (
        tr(
            "Currently: each message shows the avatars of people who have read it.",
            "当前：每条消息会显示已读用户的头像。",
        ),
        tr(
            "Currently: messages don't show who has read them.",
            "当前：消息不显示已读人员。",
        ),
    )
}

fn show_typing_notices_desc() -> (&'static str, &'static str) {
    (
        tr(
            "Currently: a notice appears in a room when others are typing.",
            "当前：他人在房间内输入时会显示提示。",
        ),
        tr(
            "Currently: you won't see when others are typing.",
            "当前：不显示他人的输入状态提示。",
        ),
    )
}

fn mouse_drag_scrolling_desc() -> (&'static str, &'static str) {
    (
        tr(
            "Currently: scroll via mouse wheel, trackpad, or clicking and dragging.",
            "当前：可通过鼠标滚轮、触控板或按住拖动来滚动。",
        ),
        tr(
            "Currently: scroll via mouse wheel or trackpad swipes.",
            "当前：仅通过鼠标滚轮或触控板滑动来滚动。",
        ),
    )
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.AppearanceSettings = #(AppearanceSettings::register_widget(vm)) {
        width: Fill, height: Fit
        flow: Down,

        mod.widgets.SettingsGroupTitle { text: #(tr("Display", "显示")) }
        mod.widgets.SettingsCard {
            theme_setting := mod.widgets.SettingsItem {
                mod.widgets.SettingsRow {
                    mod.widgets.SettingsRowLabel { text: #(tr("Theme:", "主题：")) }
                    appearance_dropdown := mod.widgets.RobrixSettingsDropDown {
                        labels: [#(tr("Auto (follow system)", "自动（跟随系统）")), #(tr("Light Theme", "浅色主题")), #(tr("Dark Theme", "深色主题"))]
                        selected_item: 0
                    }
                }
                appearance_description := mod.widgets.SettingsItemDescription {
                    body: "" // set dynamically, see `appearance_description()`
                }
            }

            language_setting := mod.widgets.SettingsItem {
                mod.widgets.SettingsRow {
                    mod.widgets.SettingsRowLabel { text: #(tr("Language:", "语言：")) }
                    language_dropdown := mod.widgets.RobrixSettingsDropDown {
                        labels: [#(tr("Auto (follow system)", "自动（跟随系统）")), "English", "简体中文"]
                        selected_item: 0
                    }
                }
                language_description := mod.widgets.SettingsItemDescription {
                    body: "" // set dynamically, see `language_description()`
                }
            }

            view_mode_setting := mod.widgets.SettingsItem {
                mod.widgets.SettingsRow {
                    mod.widgets.SettingsRowLabel { text: #(tr("View mode:", "视图模式：")) }
                    view_mode_dropdown := mod.widgets.RobrixSettingsDropDown {
                        labels: [#(tr("Automatic (default)", "自动（默认）")), #(tr("Force wide (desktop)", "强制宽屏（桌面）")), #(tr("Force narrow (mobile)", "强制窄屏（移动）"))]
                        selected_item: 0
                    }
                }
                view_mode_description := mod.widgets.SettingsItemDescription {
                    body: "" // set dynamically, see `view_mode_description()`
                }
            }

            ui_zoom_setting := mod.widgets.SettingsItem {
                mod.widgets.SettingsRow {
                    mod.widgets.SettingsRowLabel { text: #(tr("UI zoom:", "界面缩放：")) }

                    ui_zoom_controls := View {
                        width: Fit
                        height: Fit
                        flow: Right,
                        margin: Inset{left: -0.5, top: 6, bottom: 6}
                        align: Align{y: 0.5}
                        spacing: 4

                        ui_zoom_minus_button := RobrixNeutralIconButton {
                            width: 28, height: 28,
                            padding: 0
                            align: Align{x: 0.5, y: 0.5}
                            draw_text +: {
                                text_style: mod.widgets.SETTINGS_REGULAR_TEXT_STYLE { font_size: 14 },
                            }
                            text: "-"
                        }

                        ui_zoom_input := RobrixTextInput {
                            width: 60, height: Fit
                            align: Align {y: 0.5}
                            padding: Inset{left: 8, right: 8, top: 5, bottom: 5}
                            empty_text: "100%"
                            autocapitalize: None,
                            autocorrect: Disabled,
                        }

                        ui_zoom_plus_button := RobrixNeutralIconButton {
                            width: 28, height: 28,
                            padding: 0
                            align: Align{x: 0.5, y: 0.5}
                            draw_text +: {
                                text_style: mod.widgets.SETTINGS_REGULAR_TEXT_STYLE { font_size: 14 },
                            }
                            text: "+"
                        }
                    }
                }
                ui_zoom_description := mod.widgets.SettingsItemDescription {
                    body: "" // set dynamically, see `ui_zoom_description()`
                }
            }

            // Hidden where there's nothing simpler to switch to.
            text_rendering_setting := mod.widgets.SettingsItem {
                simpler_text_rendering_toggle := mod.widgets.RobrixSettingsToggle {
                    active: false,
                    text: #(tr("Use simpler text rendering", "使用更简洁的文字渲染"))
                }
                mod.widgets.SettingsSectionDescription {
                    body: #(tr(
                        "Draws text faster on older devices, but it may look slightly softer.",
                        "在较旧设备上文字绘制更快，但可能会显得略微柔和。",
                    ))
                }
            }
        }

        mod.widgets.SettingsGroupTitle { text: #(tr("Timeline", "消息时间线")) }
        mod.widgets.SettingsCard {
            show_read_receipts_setting := mod.widgets.SettingsItem {
                show_read_receipts_toggle := mod.widgets.RobrixSettingsToggle {
                    active: true,
                    text: #(tr("Show who has seen/read a message", "显示消息已读人员"))
                }
                show_read_receipts_description := mod.widgets.SettingsSectionDescription {
                    body: "" // set dynamically, see `show_read_receipts_desc()`
                }
            }
            show_typing_notices_setting := mod.widgets.SettingsItem {
                show_typing_notices_toggle := mod.widgets.RobrixSettingsToggle {
                    active: true,
                    text: #(tr("Show when others are typing", "显示他人正在输入"))
                }
                show_typing_notices_description := mod.widgets.SettingsSectionDescription {
                    body: "" // set dynamically, see `show_typing_notices_desc()`
                }
            }
        }

        mod.widgets.SettingsGroupTitle { text: #(tr("Scrolling", "滚动")) }
        mod.widgets.SettingsCard {
            hide_header_on_scroll_setting := mod.widgets.SettingsItem {
                hide_header_on_scroll_toggle := mod.widgets.RobrixSettingsToggle {
                    active: true,
                    text: #(tr("Hide top bar while scrolling", "滚动时隐藏顶部栏"))
                }
            }
            hide_bottom_bars_on_scroll_setting := mod.widgets.SettingsItem {
                hide_bottom_bars_on_scroll_toggle := mod.widgets.RobrixSettingsToggle {
                    active: false,
                    text: #(tr("Fully hide bottom bar while scrolling", "滚动时完全隐藏底部栏"))
                }
            }
            // Hidden where a mouse acts like a touch, which can always drag to scroll.
            mouse_drag_scrolling_setting := mod.widgets.SettingsItem {
                mouse_drag_scrolling_toggle := mod.widgets.RobrixSettingsToggle {
                    active: true,
                    text: #(tr("Click and drag to scroll", "按住拖动滚动"))
                }
                mouse_drag_scrolling_description := mod.widgets.SettingsSectionDescription {
                    body: "" // set dynamically, see `mouse_drag_scrolling_desc()`
                }
            }
        }
    }
}


/// The Appearance category of the settings screen.
///
/// Like the other categories, it reads and writes [`AppState::app_prefs`] in response to user interactions,
/// and emits [`AppPreferencesAction`]s so other widgets can apply changes live.
#[derive(Script, Widget)]
pub struct AppearanceSettings {
    #[deref] view: View,
}

impl ScriptHook for AppearanceSettings {
    fn on_after_apply(
        &mut self,
        vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        // The apply walk just reset every code-set field here to its DSL default.
        // Restore them inline before any draw fires, since doing it later
        // in `handle_event` would produce a one-frame flicker.
        //
        // Prefs come from the global mirror cuz the apply walk runs with
        // an empty `Scope`. The mirror is kept in sync by `on_*_changed`
        // in `app_preferences.rs`.
        if !apply.is_script_reapply() {
            return;
        }
        vm.with_cx_mut(|cx| {
            let prefs = cx.global::<AppPreferencesGlobal>().0.clone();
            Self::populate_safe(cx, &self.view, &prefs);
        });
    }
}

impl Widget for AppearanceSettings {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        if let Event::Actions(actions) = event {
            self.handle_actions(cx, actions, scope);
        }
        self.view.handle_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl AppearanceSettings {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions, scope: &mut Scope) {
        // A hidden settings screen can't be clicked, but certainly actions (non-interactive)
        // should still be handled even if the settings screen isn't shown.
        let is_shown = is_settings_screen_shown(scope);
        let app_state = scope.data.get_mut::<AppState>().unwrap();

        if is_shown && let Some(index) = self.view.drop_down2(cx, ids!(appearance_dropdown)).changed(actions) {
            let new_appearance = Appearance::from_index(index);
            if new_appearance != cx.global::<AppearanceGlobal>().0 {
                set_appearance(cx, new_appearance);
                Self::update_appearance_description(cx, &self.view, new_appearance);
                enqueue_popup_notification(
                    tr("Updated appearance setting.", "已更新主题设置。"),
                    PopupKind::Success,
                    Some(3.0),
                );
            }
        }

        if is_shown && let Some(index) = self.view.drop_down2(cx, ids!(language_dropdown)).changed(actions) {
            let new_language = Language::from_index(index);
            if new_language != cx.global::<LanguageGlobal>().0 {
                i18n::set_language(cx, new_language);
                Self::update_language_description(cx, &self.view, new_language);
                let message = if new_language.resolve() != i18n::active() {
                    tr(
                        "Language saved. Restart Robrix to apply.",
                        "语言已保存，请重启 Robrix 后生效。",
                    )
                } else {
                    tr("Updated language setting.", "已更新语言设置。")
                };
                enqueue_popup_notification(
                    message,
                    PopupKind::Success,
                    Some(4.0),
                );
            }
        }

        if is_shown && let Some(index) = self.view.drop_down2(cx, ids!(view_mode_dropdown)).changed(actions) {
            let new_mode = ViewModeOverride::from_index(index);
            if new_mode != app_state.app_prefs.view_mode {
                app_state.app_prefs.view_mode = new_mode;
                Self::update_view_mode_description(cx, &self.view, new_mode);
                app_state.app_prefs.on_view_mode_changed(cx);
                enqueue_popup_notification(
                    tr("Updated view mode setting.", "已更新视图模式设置。"),
                    PopupKind::Success,
                    Some(3.0),
                );
            }
        }

        let ui_zoom_input = self.view.text_input(cx, ids!(ui_zoom_input));

        // A tap on minus or plus can blur the input in the same batch, so we commit what was typed first.
        if ui_zoom_input.returned(actions).is_some() || ui_zoom_input.key_focus_lost(actions) {
            let text = ui_zoom_input.text();
            match parse_zoom_percent(&text) {
                Some(multiplier) => {
                    let new_zoom = UiZoom::new(multiplier);
                    if new_zoom != app_state.app_prefs.ui_zoom {
                        app_state.app_prefs.ui_zoom = new_zoom;
                        app_state.app_prefs.on_ui_zoom_changed(cx);
                    } else {
                        ui_zoom_input.set_text(cx, &new_zoom.format_percent());
                    }
                }
                None if !text.trim().is_empty() => {
                    enqueue_popup_notification(
                        tr(
                            "UI zoom must be a positive percentage, like 100 or 125%.",
                            "界面缩放必须是正百分比，例如 100 或 125%。",
                        ),
                        PopupKind::Error,
                        Some(4.0),
                    );
                    ui_zoom_input.set_text(cx, &app_state.app_prefs.ui_zoom.format_percent());
                }
                None => { }
            }
        }

        if is_shown && self.view.button(cx, ids!(ui_zoom_minus_button)).clicked(actions) {
            let new_zoom = app_state.app_prefs.ui_zoom.zoom_out_by(UiZoom::BUTTON_STEP);
            if new_zoom != app_state.app_prefs.ui_zoom {
                app_state.app_prefs.ui_zoom = new_zoom;
                app_state.app_prefs.on_ui_zoom_changed(cx);
            }
        }

        if is_shown && self.view.button(cx, ids!(ui_zoom_plus_button)).clicked(actions) {
            let new_zoom = app_state.app_prefs.ui_zoom.zoom_in_by(UiZoom::BUTTON_STEP);
            if new_zoom != app_state.app_prefs.ui_zoom {
                app_state.app_prefs.ui_zoom = new_zoom;
                app_state.app_prefs.on_ui_zoom_changed(cx);
            }
        }

        for action in actions {
            if let Some(AppPreferencesAction::UiZoomChanged(new_zoom)) = action.downcast_ref() {
                let new_zoom = *new_zoom;
                if new_zoom != app_state.app_prefs.ui_zoom {
                    app_state.app_prefs.ui_zoom = new_zoom;
                }
                ui_zoom_input.set_text(cx, &new_zoom.format_percent());
            }
        }

        if is_shown
            && let Some(enabled) = self.view.check_box(cx, ids!(simpler_text_rendering_toggle)).changed(actions)
            && enabled != is_simpler_text_rendering_enabled(cx)
        {
            set_simpler_text_rendering(cx, enabled);
            enqueue_popup_notification(
                tr("Updated text rendering.", "已更新文字渲染设置。"),
                PopupKind::Success,
                Some(3.0),
            );
        }

        if is_shown
            && let Some(show) = self.view.check_box(cx, ids!(show_read_receipts_toggle)).changed(actions)
            && show != app_state.app_prefs.show_read_receipts
        {
            app_state.app_prefs.show_read_receipts = show;
            update_toggle_description(cx, &self.view, ids!(show_read_receipts_description), show, show_read_receipts_desc());
            app_state.app_prefs.on_show_read_receipts_changed(cx);
            enqueue_popup_notification(
                tr("Updated read receipt visibility.", "已更新已读回执显示设置。"),
                PopupKind::Success,
                Some(3.0),
            );
        }

        if is_shown
            && let Some(show) = self.view.check_box(cx, ids!(show_typing_notices_toggle)).changed(actions)
            && show != app_state.app_prefs.show_typing_notices
        {
            app_state.app_prefs.show_typing_notices = show;
            update_toggle_description(cx, &self.view, ids!(show_typing_notices_description), show, show_typing_notices_desc());
            app_state.app_prefs.on_show_typing_notices_changed(cx);
            enqueue_popup_notification(
                tr("Updated typing notification visibility.", "已更新输入状态提示设置。"),
                PopupKind::Success,
                Some(3.0),
            );
        }

        if is_shown
            && let Some(hide) = self.view.check_box(cx, ids!(hide_header_on_scroll_toggle)).changed(actions)
            && hide != app_state.app_prefs.hide_header_on_scroll
        {
            app_state.app_prefs.hide_header_on_scroll = hide;
            app_state.app_prefs.on_hide_header_on_scroll_changed(cx);
            enqueue_popup_notification(
                tr("Updated top bar scrolling.", "已更新顶部栏滚动设置。"),
                PopupKind::Success,
                Some(3.0),
            );
        }

        if is_shown
            && let Some(hide) = self.view.check_box(cx, ids!(hide_bottom_bars_on_scroll_toggle)).changed(actions)
            && hide != app_state.app_prefs.hide_bottom_bars_on_scroll
        {
            app_state.app_prefs.hide_bottom_bars_on_scroll = hide;
            app_state.app_prefs.on_hide_bottom_bars_on_scroll_changed(cx);
            enqueue_popup_notification(
                tr("Updated bottom bar scrolling.", "已更新底部栏滚动设置。"),
                PopupKind::Success,
                Some(3.0),
            );
        }

        if is_shown
            && let Some(enabled) = self.view.check_box(cx, ids!(mouse_drag_scrolling_toggle)).changed(actions)
            && enabled != app_state.app_prefs.mouse_drag_scrolling
        {
            app_state.app_prefs.mouse_drag_scrolling = enabled;
            update_toggle_description(cx, &self.view, ids!(mouse_drag_scrolling_description), enabled, mouse_drag_scrolling_desc());
            app_state.app_prefs.on_mouse_drag_scrolling_changed(cx);
            enqueue_popup_notification(
                tr("Updated mouse drag scrolling.", "已更新鼠标拖动滚动设置。"),
                PopupKind::Success,
                Some(3.0),
            );
        }
    }

    /// Populates the widget from the given prefs. Called on initial open
    /// or when fresh prefs arrive.
    ///
    /// Don't call from `Event::ScriptReapply`. Code-set fields are handled
    /// in [`Self::on_after_apply`], and animator-driven fields are restored
    /// by the codegen apply chain.
    pub fn populate(&mut self, cx: &mut Cx, prefs: &AppPreferences) {
        Self::populate_safe(cx, &self.view, prefs);

        // The animator setup below uses `set_active(Animate::No)` →
        // `animator_cut` → `cx.with_vm`, which would panic from
        // `on_after_apply`. Fine here cuz we're outside any apply walk.
        self.view.check_box(cx, ids!(show_read_receipts_toggle))
            .set_active(cx, prefs.show_read_receipts, Animate::No);
        self.view.check_box(cx, ids!(show_typing_notices_toggle))
            .set_active(cx, prefs.show_typing_notices, Animate::No);
        self.view.check_box(cx, ids!(mouse_drag_scrolling_toggle))
            .set_active(cx, prefs.mouse_drag_scrolling, Animate::No);
        self.view.check_box(cx, ids!(hide_header_on_scroll_toggle))
            .set_active(cx, prefs.hide_header_on_scroll, Animate::No);
        self.view.check_box(cx, ids!(hide_bottom_bars_on_scroll_toggle))
            .set_active(cx, prefs.hide_bottom_bars_on_scroll, Animate::No);
        let is_simpler_text_rendering = is_simpler_text_rendering_enabled(cx);
        self.view.check_box(cx, ids!(simpler_text_rendering_toggle))
            .set_active(cx, is_simpler_text_rendering, Animate::No);
    }

    /// Re-populated fields set by code, for use after an apply action reset things to DSL defaults.
    ///
    /// This is safe to call from `on_after_apply` inside `vm.with_cx_mut`,
    /// which hands the VM back to `cx` so the animator can run right away.
    fn populate_safe(cx: &mut Cx, view: &View, prefs: &AppPreferences) {
        let appearance = cx.global::<AppearanceGlobal>().0;
        view.drop_down2(cx, ids!(appearance_dropdown))
            .set_selected_item(cx, appearance.to_index());
        Self::update_appearance_description(cx, view, appearance);

        let language = cx.global::<LanguageGlobal>().0;
        view.drop_down2(cx, ids!(language_dropdown))
            .set_selected_item(cx, language.to_index());
        Self::update_language_description(cx, view, language);

        view.drop_down2(cx, ids!(view_mode_dropdown))
            .set_selected_item(cx, prefs.view_mode.to_index());
        Self::update_view_mode_description(cx, view, prefs.view_mode);

        update_toggle_description(cx, view, ids!(show_read_receipts_description), prefs.show_read_receipts, show_read_receipts_desc());
        update_toggle_description(cx, view, ids!(show_typing_notices_description), prefs.show_typing_notices, show_typing_notices_desc());
        update_toggle_description(cx, view, ids!(mouse_drag_scrolling_description), prefs.mouse_drag_scrolling, mouse_drag_scrolling_desc());

        view.text_input(cx, ids!(ui_zoom_input))
            .set_text(cx, &prefs.ui_zoom.format_percent());
        view.html(cx, ids!(ui_zoom_description))
            .set_text(cx, ui_zoom_description());

        // A mouse on iOS/Android acts like a touch, which can always drag to scroll.
        view.widget(cx, ids!(mouse_drag_scrolling_setting))
            .set_visible(cx, !cfg!(any(target_os = "ios", target_os = "android")));
        // Linux and Windows already draw small text from the atlas, so there's nothing simpler to switch to.
        view.widget(cx, ids!(text_rendering_setting))
            .set_visible(cx, !cfg!(any(target_os = "linux", target_os = "windows")));
    }

    fn update_appearance_description(cx: &mut Cx, view: &View, appearance: Appearance) {
        view.html(cx, ids!(appearance_description)).set_text(cx, appearance_description(appearance));
    }

    fn update_language_description(cx: &mut Cx, view: &View, language: Language) {
        view.html(cx, ids!(language_description)).set_text(cx, &language_description(language));
    }

    fn update_view_mode_description(cx: &mut Cx, view: &View, view_mode: ViewModeOverride) {
        view.html(cx, ids!(view_mode_description)).set_text(cx, view_mode_description(view_mode));
    }
}

impl AppearanceSettingsRef {
    /// See [`AppearanceSettings::populate`].
    pub fn populate(&self, cx: &mut Cx, prefs: &AppPreferences) {
        let Some(mut inner) = self.borrow_mut() else { return };
        inner.populate(cx, prefs);
    }
}

fn parse_zoom_percent(text: &str) -> Option<f32> {
    let trimmed = text.trim().trim_end_matches('%').trim();
    if trimmed.is_empty() {
        return None;
    }
    let percent = trimmed.parse::<f32>().ok()?;
    if percent.is_finite() && percent > 0.0 {
        Some(percent / 100.0)
    } else {
        None
    }
}
