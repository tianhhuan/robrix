//! The Media category of the settings screen: when to show media, thumbnail sizes, link previews and avatars.

use makepad_widgets::*;

use crate::{
    app::AppState,
    i18n::tr,
    settings::{is_settings_screen_shown, select_radio, set_input_enabled, set_toggle_enabled, app_preferences::{AppPreferences, AppPreferencesGlobal, AutoShowMedia, LinkPreviewStyle, ThumbnailMaxHeight}, media_preview_config::{MediaPreviewConfigAction, set_auto_show_media, set_hide_invite_avatars}},
    shared::popup_list::{enqueue_popup_notification, PopupKind},
};

fn auto_show_media_desc(auto_show_media: AutoShowMedia) -> &'static str {
    match auto_show_media {
        AutoShowMedia::Always => tr(
            "Currently: media is fetched and shown automatically in all rooms.",
            "当前：在所有房间中自动获取并显示媒体。",
        ),
        AutoShowMedia::InPrivateRooms => tr(
            "Currently: media is only fetched and shown automatically in private rooms. In public rooms, tap/click on media to show it.",
            "当前：仅在私密房间中自动获取并显示媒体。在公开房间中，点击媒体即可显示。",
        ),
        AutoShowMedia::Never => tr(
            "Currently: media is never fetched and shown automatically in any room. You must tap/click on media to show it.",
            "当前：在任何房间都不会自动获取或显示媒体，需要点击媒体后才显示。",
        ),
    }
}

/// The radio buttons of each [`AutoShowMedia`] choice, in the order of its indexes.
const AUTO_SHOW_MEDIA_RADIOS: &[&[LiveId]] = ids_array!(auto_show_media_always_radio, auto_show_media_private_rooms_radio, auto_show_media_never_radio);

fn hide_invite_avatars_desc(prefs: &AppPreferences) -> &'static str {
    if prefs.hides_all_avatars() {
        tr(
            "Currently: the Avatar settings above already hide all avatars.",
            "当前：上方的头像设置已隐藏所有头像。",
        )
    } else if prefs.hide_invite_avatars {
        tr(
            "Currently: avatars in invites are never fetched nor shown automatically.",
            "当前：不会自动获取或显示邀请中的头像。",
        )
    } else {
        tr(
            "Currently: avatars in invites are fetched and shown automatically (unless the above Avatar settings hide them).",
            "当前：自动获取并显示邀请中的头像（除非上方头像设置将其隐藏）。",
        )
    }
}

fn link_preview_style_desc(style: LinkPreviewStyle) -> &'static str {
    match style {
        LinkPreviewStyle::Automatic => tr(
            "Currently: a link's image goes beside its text, or above it if there isn't enough room.<br>Links to images and GIFs show a bigger image.",
            "当前：链接图片显示在文字旁，空间不足时显示在上方。<br>图片和 GIF 链接会显示更大的预览图。",
        ),
        LinkPreviewStyle::Compact => tr(
            "Currently: a link's image always goes beside its text.",
            "当前：链接图片始终显示在文字旁。",
        ),
        LinkPreviewStyle::Large => tr(
            "Currently: a link's image always goes above its text.<br>Links to images and GIFs show a bigger image.",
            "当前：链接图片始终显示在文字上方。<br>图片和 GIF 链接会显示更大的预览图。",
        ),
        LinkPreviewStyle::Off => tr(
            "Currently: links in messages don't fetch or show previews.",
            "当前：消息中的链接不获取或显示预览。",
        ),
    }
}

const DEFAULT_CUSTOM_THUMB_HEIGHT: u32 = 300;

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.MediaSettings = #(MediaSettings::register_widget(vm)) {
        width: Fill, height: Fit
        flow: Down,

        mod.widgets.SettingsGroupTitle { text: #(tr("Media within Messages", "消息中的媒体")) }
        mod.widgets.SettingsGroupDescription {
            body: #(tr(
                "Media includes images, stickers, GIFs, custom emoji, and more.",
                "媒体包括图片、贴纸、GIF、自定义表情等。",
            ))
        }
        mod.widgets.SettingsCard {
            auto_show_media_setting := mod.widgets.SettingsItem {
                mod.widgets.SettingsItemLabel {
                    margin: Inset{top: 8, bottom: 5}
                    text: #(tr("Automatically fetch and show media:", "自动获取并显示媒体："))
                }
                View {
                    width: Fill, height: Fit
                    flow: Down,
                    margin: Inset{bottom: 4},
                    spacing: 4,

                    auto_show_media_always_radio := mod.widgets.RobrixSettingsRadioButton {
                        text: #(tr("Always, in all rooms (default)", "始终在所有房间中（默认）"))
                    }
                    auto_show_media_private_rooms_radio := mod.widgets.RobrixSettingsRadioButton {
                        text: #(tr("Only in private rooms", "仅在私密房间中"))
                    }
                    auto_show_media_never_radio := mod.widgets.RobrixSettingsRadioButton {
                        text: #(tr("Never (reduces data usage)", "从不（节省流量）"))
                    }
                }
                auto_show_media_description := mod.widgets.SettingsItemDescription {
                    body: "" // set dynamically, see `auto_show_media_desc()`
                }
            }

            thumbnail_height_setting := mod.widgets.SettingsItem {
                mod.widgets.SettingsItemLabel {
                    margin: Inset{top: 8, bottom: 5}
                    text: #(tr("Maximum height of thumbnails & previews:", "缩略图与预览最大高度："))
                }
                View {
                    width: Fill, height: Fit
                    flow: Down,
                    margin: Inset{bottom: 4},
                    spacing: 4,

                    thumb_small_radio := mod.widgets.RobrixSettingsRadioButton {
                        text: #(tr("Small (200 pixels)", "小（200 像素）"))
                    }

                    thumb_medium_radio := mod.widgets.RobrixSettingsRadioButton {
                        text: #(tr("Medium (300 pixels, default)", "中（300 像素，默认）"))
                    }

                    thumb_large_radio := mod.widgets.RobrixSettingsRadioButton {
                        text: #(tr("Large (400 pixels)", "大（400 像素）"))
                    }

                    View {
                        width: Fill, height: Fit
                        flow: Right,
                        align: Align{y: 0.5}
                        spacing: 6,

                        thumb_custom_radio := mod.widgets.RobrixSettingsRadioButton {
                            text: #(tr("Custom:", "自定义："))
                        }

                        // Read-only by default, enabled when `thumb_custom_radio` is selected.
                        thumb_custom_input := RobrixTextInput {
                            width: 60, height: Fit
                            padding: Inset{left: 8, right: 8, top: 5, bottom: 5}
                            empty_text: "300"
                            autocapitalize: None,
                            autocorrect: Disabled,
                            is_read_only: true
                            // Starts out disabled because it's read-only by default.
                            animator +: { disabled: { default: @on } }
                        }

                        Label {
                            width: Fit, height: Fit
                            draw_text +: {
                                color: (MESSAGE_TEXT_COLOR),
                                text_style: MESSAGE_TEXT_STYLE { font_size: 11 },
                            }
                            text: #(tr("pixels", "像素"))
                        }
                    }
                }
            }

            link_preview_style_setting := mod.widgets.SettingsItem {
                mod.widgets.SettingsRow {
                    mod.widgets.SettingsRowLabel { text: #(tr("Link previews:", "链接预览：")) }
                    link_preview_style_dropdown := mod.widgets.RobrixSettingsDropDown {
                        width: 220,
                        labels: [#(tr("Automatic (default)", "自动（默认）")), #(tr("Compact", "紧凑")), #(tr("Large", "大图")), #(tr("Off", "关闭"))]
                        selected_item: 0
                    }
                }
                link_preview_style_description := mod.widgets.SettingsItemDescription {
                    body: "" // set dynamically, see `link_preview_style_desc()`
                }
            }
        }

        mod.widgets.SettingsGroupTitle { text: #(tr("Avatars", "头像")) }
        mod.widgets.SettingsCard {
            hide_user_avatars_setting := mod.widgets.SettingsItem {
                hide_user_avatars_toggle := mod.widgets.RobrixSettingsToggle {
                    active: false,
                    text: #(tr("Hide user avatars", "隐藏用户头像"))
                }
            }
            hide_room_avatars_setting := mod.widgets.SettingsItem {
                hide_room_avatars_toggle := mod.widgets.RobrixSettingsToggle {
                    active: false,
                    text: #(tr("Hide room avatars", "隐藏房间头像"))
                }
            }
            hide_space_avatars_setting := mod.widgets.SettingsItem {
                hide_space_avatars_toggle := mod.widgets.RobrixSettingsToggle {
                    active: false,
                    text: #(tr("Hide space avatars", "隐藏空间头像"))
                }
            }
            // Disabled while all of the toggles above are on.
            hide_invite_avatars_setting := mod.widgets.SettingsItem {
                hide_invite_avatars_toggle := mod.widgets.RobrixSettingsToggle {
                    active: false,
                    text: #(tr("Hide user and room avatars for invites", "隐藏邀请中的用户和房间头像"))
                }
                hide_invite_avatars_description := mod.widgets.SettingsSectionDescription {
                    body: "" // set dynamically, see `hide_invite_avatars_desc()`
                }
            }
        }
    }
}


/// The Media category of the settings screen.
#[derive(Script, Widget)]
pub struct MediaSettings {
    #[deref] view: View,
}

impl ScriptHook for MediaSettings {
    fn on_after_apply(
        &mut self,
        vm: &mut ScriptVm,
        apply: &Apply,
        _scope: &mut Scope,
        _value: ScriptValue,
    ) {
        // See `AppearanceSettings::on_after_apply()`.
        if !apply.is_script_reapply() {
            return;
        }
        vm.with_cx_mut(|cx| {
            let prefs = cx.global::<AppPreferencesGlobal>().0.clone();
            Self::populate_safe(cx, &self.view, &prefs);
        });
    }
}

impl Widget for MediaSettings {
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

impl MediaSettings {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions, scope: &mut Scope) {
        let is_shown = is_settings_screen_shown(scope);
        let app_state = scope.data.get_mut::<AppState>().unwrap();

        if is_shown && let Some(index) = self.view.radio_button_set(cx, AUTO_SHOW_MEDIA_RADIOS).selected(cx, actions) {
            let new_auto_show_media = AutoShowMedia::from_index(index);
            if new_auto_show_media != app_state.app_prefs.auto_show_media {
                set_auto_show_media(cx, app_state, new_auto_show_media);
                Self::update_auto_show_media_description(cx, &self.view, new_auto_show_media);
                enqueue_popup_notification(
                    tr("Updated image visibility.", "已更新图片显示设置。"),
                    PopupKind::Success,
                    Some(3.0),
                );
            }
        }

        let prefs = &mut app_state.app_prefs;
        let mut is_avatar_visibility_changed = false;
        for (toggle, is_hidden) in [
            (ids!(hide_user_avatars_toggle), &mut prefs.hide_user_avatars),
            (ids!(hide_room_avatars_toggle), &mut prefs.hide_room_avatars),
            (ids!(hide_space_avatars_toggle), &mut prefs.hide_space_avatars),
        ] {
            if is_shown
                && let Some(hide) = self.view.check_box(cx, toggle).changed(actions)
                && hide != *is_hidden
            {
                *is_hidden = hide;
                is_avatar_visibility_changed = true;
            }
        }
        if is_avatar_visibility_changed {
            prefs.on_hide_avatars_changed(cx);
            set_toggle_enabled(cx, &self.view, ids!(hide_invite_avatars_setting), ids!(hide_invite_avatars_toggle), !prefs.hides_all_avatars(), Animate::Yes);
            Self::update_hide_invite_avatars_description(cx, &self.view, prefs);
            enqueue_popup_notification(
                tr("Updated avatar visibility.", "已更新头像显示设置。"),
                PopupKind::Success,
                Some(3.0),
            );
        }

        if is_shown
            && let Some(hide) = self.view.check_box(cx, ids!(hide_invite_avatars_toggle)).changed(actions)
            && hide != app_state.app_prefs.hide_invite_avatars
        {
            set_hide_invite_avatars(cx, app_state, hide);
            Self::update_hide_invite_avatars_description(cx, &self.view, &app_state.app_prefs);
            enqueue_popup_notification(
                tr("Updated the visibility of avatars in invites.", "已更新邀请中头像的显示设置。"),
                PopupKind::Success,
                Some(3.0),
            );
        }

        // The user can also change these in their other clients.
        if actions.iter().any(|action| matches!(action.downcast_ref(), Some(MediaPreviewConfigAction::Updated { .. }))) {
            let prefs = &app_state.app_prefs;
            select_radio(cx, &self.view, AUTO_SHOW_MEDIA_RADIOS, prefs.auto_show_media.to_index(), Animate::Yes);
            Self::update_auto_show_media_description(cx, &self.view, prefs.auto_show_media);
            self.view.check_box(cx, ids!(hide_invite_avatars_toggle))
                .set_active(cx, prefs.hide_invite_avatars, Animate::Yes);
            Self::update_hide_invite_avatars_description(cx, &self.view, prefs);
        }

        let custom_input = self.view.text_input(cx, ids!(thumb_custom_input));
        if is_shown
            && let Some(selected) = self.view.radio_button_set(cx, ids_array!(
                thumb_small_radio,
                thumb_medium_radio,
                thumb_large_radio,
                thumb_custom_radio,
            )).selected(cx, actions)
        {
            let existing_custom = match app_state.app_prefs.thumbnail_max_height {
                ThumbnailMaxHeight::Custom(v) => Some(v),
                _ => parse_custom_thumb_height(&custom_input.text()),
            };
            let new_thumb = match selected {
                0 => ThumbnailMaxHeight::Small,
                1 => ThumbnailMaxHeight::Medium,
                2 => ThumbnailMaxHeight::Large,
                3 => ThumbnailMaxHeight::Custom(existing_custom.unwrap_or(DEFAULT_CUSTOM_THUMB_HEIGHT)),
                _ => ThumbnailMaxHeight::default(),
            };
            let custom_now = matches!(new_thumb, ThumbnailMaxHeight::Custom(_));
            set_input_enabled(cx, &self.view, ids!(thumb_custom_input), custom_now, Animate::Yes);
            if new_thumb != app_state.app_prefs.thumbnail_max_height {
                app_state.app_prefs.thumbnail_max_height = new_thumb;
                app_state.app_prefs.on_thumbnail_max_height_changed(cx);
                enqueue_popup_notification(
                    tr("Updated max image thumbnail height.", "已更新图片缩略图最大高度。"),
                    PopupKind::Success,
                    Some(3.0),
                );
            }
            // If Custom is now selected, reflect the current value in the input.
            if let ThumbnailMaxHeight::Custom(v) = new_thumb {
                custom_input.set_text(cx, &v.to_string());
            }
        }

        if is_shown && let Some(index) = self.view.drop_down2(cx, ids!(link_preview_style_dropdown)).changed(actions) {
            let new_style = LinkPreviewStyle::from_index(index);
            if new_style != app_state.app_prefs.link_preview_style {
                app_state.app_prefs.link_preview_style = new_style;
                Self::update_link_preview_style_description(cx, &self.view, new_style);
                app_state.app_prefs.on_link_preview_style_changed(cx);
                enqueue_popup_notification(
                    tr("Updated link preview style.", "已更新链接预览样式。"),
                    PopupKind::Success,
                    Some(3.0),
                );
            }
        }

        // Only process the custom thumbnail input when the user presses Enter
        // or moves key focus away from the input, not on every keypress.
        if custom_input.returned(actions).is_some() || custom_input.key_focus_lost(actions) {
            let custom_selected = matches!(
                app_state.app_prefs.thumbnail_max_height,
                ThumbnailMaxHeight::Custom(_)
            );
            if custom_selected {
                let text = custom_input.text();
                match parse_custom_thumb_height(&text) {
                    Some(v) => {
                        let new_thumb = ThumbnailMaxHeight::Custom(v);
                        if new_thumb != app_state.app_prefs.thumbnail_max_height {
                            app_state.app_prefs.thumbnail_max_height = new_thumb;
                            app_state.app_prefs.on_thumbnail_max_height_changed(cx);
                            enqueue_popup_notification(
                                tr("Updated max image thumbnail height.", "已更新图片缩略图最大高度。"),
                                PopupKind::Success,
                                Some(3.0),
                            );
                        }
                    }
                    None if !text.trim().is_empty() => {
                        enqueue_popup_notification(
                            tr(
                                "Custom thumbnail height must be a positive whole number.",
                                "自定义缩略图高度必须是正整数。",
                            ),
                            PopupKind::Error,
                            Some(4.0),
                        );
                    }
                    None => { /* empty: leave the preference unchanged */ }
                }
            }
        }
    }

    /// Populates the widget from the given prefs. Called on initial open
    /// or when fresh prefs arrive.
    ///
    /// Don't call from `Event::ScriptReapply`; see [`Self::populate_safe`].
    pub fn populate(&mut self, cx: &mut Cx, prefs: &AppPreferences) {
        Self::populate_safe(cx, &self.view, prefs);

        // These use `set_active(Animate::No)`, which would panic from `on_after_apply`.
        select_radio(cx, &self.view, AUTO_SHOW_MEDIA_RADIOS, prefs.auto_show_media.to_index(), Animate::No);
        self.view.check_box(cx, ids!(hide_user_avatars_toggle))
            .set_active(cx, prefs.hide_user_avatars, Animate::No);
        self.view.check_box(cx, ids!(hide_room_avatars_toggle))
            .set_active(cx, prefs.hide_room_avatars, Animate::No);
        self.view.check_box(cx, ids!(hide_space_avatars_toggle))
            .set_active(cx, prefs.hide_space_avatars, Animate::No);
        self.view.check_box(cx, ids!(hide_invite_avatars_toggle))
            .set_active(cx, prefs.hide_invite_avatars, Animate::No);

        let (small, medium, large, custom, custom_text) = match prefs.thumbnail_max_height {
            ThumbnailMaxHeight::Small => (true, false, false, false, String::new()),
            ThumbnailMaxHeight::Medium => (false, true, false, false, String::new()),
            ThumbnailMaxHeight::Large => (false, false, true, false, String::new()),
            ThumbnailMaxHeight::Custom(v) => (false, false, false, true, v.to_string()),
        };
        self.view.radio_button(cx, ids!(thumb_small_radio)).set_active(cx, small, Animate::No);
        self.view.radio_button(cx, ids!(thumb_medium_radio)).set_active(cx, medium, Animate::No);
        self.view.radio_button(cx, ids!(thumb_large_radio)).set_active(cx, large, Animate::No);
        self.view.radio_button(cx, ids!(thumb_custom_radio)).set_active(cx, custom, Animate::No);

        // Only write `thumb_custom_input`'s text on initial populate.
        // `on_after_apply` leaves it alone so in-progress edits survive.
        self.view.text_input(cx, ids!(thumb_custom_input)).set_text(cx, &custom_text);
    }

    /// Re-populated fields set by code, for use after an apply action reset things to DSL defaults.
    ///
    /// This is safe to call from `on_after_apply` inside `vm.with_cx_mut`.
    fn populate_safe(cx: &mut Cx, view: &View, prefs: &AppPreferences) {
        view.drop_down2(cx, ids!(link_preview_style_dropdown))
            .set_selected_item(cx, prefs.link_preview_style.to_index());
        Self::update_link_preview_style_description(cx, view, prefs.link_preview_style);
        Self::update_auto_show_media_description(cx, view, prefs.auto_show_media);
        set_toggle_enabled(cx, view, ids!(hide_invite_avatars_setting), ids!(hide_invite_avatars_toggle), !prefs.hides_all_avatars(), Animate::No);
        Self::update_hide_invite_avatars_description(cx, view, prefs);

        let custom_active = matches!(prefs.thumbnail_max_height, ThumbnailMaxHeight::Custom(_));
        set_input_enabled(cx, view, ids!(thumb_custom_input), custom_active, Animate::No);
    }

    fn update_auto_show_media_description(cx: &mut Cx, view: &View, auto_show_media: AutoShowMedia) {
        view.html(cx, ids!(auto_show_media_description)).set_text(cx, auto_show_media_desc(auto_show_media));
    }

    fn update_hide_invite_avatars_description(cx: &mut Cx, view: &View, prefs: &AppPreferences) {
        view.html(cx, ids!(hide_invite_avatars_description)).set_text(cx, hide_invite_avatars_desc(prefs));
    }

    fn update_link_preview_style_description(cx: &mut Cx, view: &View, style: LinkPreviewStyle) {
        view.html(cx, ids!(link_preview_style_description)).set_text(cx, link_preview_style_desc(style));
    }
}

impl MediaSettingsRef {
    /// See [`MediaSettings::populate`].
    pub fn populate(&self, cx: &mut Cx, prefs: &AppPreferences) {
        let Some(mut inner) = self.borrow_mut() else { return };
        inner.populate(cx, prefs);
    }
}

fn parse_custom_thumb_height(text: &str) -> Option<u32> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed.parse::<u32>().ok().filter(|v| *v > 0)
}
