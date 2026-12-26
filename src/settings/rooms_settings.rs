//! The Rooms category of the settings screen: the rooms list's filters, marking rooms as read,
//! and loading room history in the background. Its room directories come from `RoomDirectorySettings`.

use makepad_widgets::*;

use crate::{
    app::AppState,
    i18n::tr,
    persistence,
    settings::{is_settings_screen_shown, app_preferences::{AppPreferences, AppPreferencesGlobal, MarkAsReadBehavior}},
    shared::popup_list::{enqueue_popup_notification, PopupKind},
};

fn mark_as_read_desc(behavior: MarkAsReadBehavior) -> &'static str {
    match behavior {
        MarkAsReadBehavior::WhenViewingMessages => tr(
            "Currently: messages are marked as read after you scroll or interact with a timeline.",
            "当前：在你滚动或与消息时间线交互后，消息会被标为已读。",
        ),
        MarkAsReadBehavior::Manual => tr(
            "Currently: you must mark each room as read manually.",
            "当前：你需要手动将每个房间标为已读。",
        ),
    }
}

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.RoomsSettings = #(RoomsSettings::register_widget(vm)) {
        width: Fill, height: Fit
        flow: Down,

        mod.widgets.SettingsGroupTitle { text: #(tr("Rooms list", "房间列表")) }
        mod.widgets.SettingsCard {
            show_invites_in_unreads_setting := mod.widgets.SettingsItem {
                show_invites_in_unread_filters_toggle := mod.widgets.RobrixSettingsToggle {
                    active: false,
                    text: #(tr("Show Invites under Unreads & Mentions", "在未读和提及中显示邀请"))
                }
            }
            mark_as_read_setting := mod.widgets.SettingsItem {
                mod.widgets.SettingsRow {
                    mod.widgets.SettingsRowLabel { text: #(tr("Mark a room as read:", "将房间标为已读：")) }
                    mark_as_read_dropdown := mod.widgets.RobrixSettingsDropDown {
                        width: 240,
                        labels: [#(tr("When viewing messages", "查看消息时")), #(tr("Only manually", "仅手动标记"))]
                        selected_item: 0
                    }
                }
                mark_as_read_description := mod.widgets.SettingsItemDescription {
                    body: "" // set dynamically, see `mark_as_read_desc()`
                }
            }
        }

        mod.widgets.SettingsGroupTitle { text: #(tr("Room history", "房间历史")) }
        mod.widgets.SettingsCard {
            background_loading_setting := mod.widgets.SettingsItem {
                automatic_back_pagination_toggle := mod.widgets.RobrixSettingsToggle {
                    active: true,
                    text: #(tr("Load older messages in the background", "在后台加载历史消息"))
                }
                mod.widgets.SettingsSectionDescription {
                    body: #(tr(
                        "Automatically back paginates room history for a more accurate latest message and unread count, and to notify you about messages you missed. Uses more data. Only takes effect after restarting Robrix.",
                        "自动在后台向上拉取房间历史消息，以获得更准确的最新消息和未读计数，并提醒错过的消息。会消耗更多流量。重启 Robrix 后生效。",
                    ))
                }
            }
        }
    }
}


/// The Rooms category of the settings screen, apart from its room directories.
#[derive(Script, Widget)]
pub struct RoomsSettings {
    #[deref] view: View,
}

impl ScriptHook for RoomsSettings {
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

impl Widget for RoomsSettings {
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

impl RoomsSettings {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions, scope: &mut Scope) {
        let is_shown = is_settings_screen_shown(scope);
        let app_state = scope.data.get_mut::<AppState>().unwrap();

        if is_shown
            && let Some(show) = self.view.check_box(cx, ids!(show_invites_in_unread_filters_toggle)).changed(actions)
            && show != app_state.app_prefs.show_invites_in_unread_filters
        {
            app_state.app_prefs.show_invites_in_unread_filters = show;
            app_state.app_prefs.on_show_invites_in_unread_filters_changed(cx);
            enqueue_popup_notification(
                tr("Updated the Unreads and Mentions filters.", "已更新“未读和提及”筛选设置。"),
                PopupKind::Success,
                Some(3.0),
            );
        }

        if is_shown && let Some(index) = self.view.drop_down2(cx, ids!(mark_as_read_dropdown)).changed(actions) {
            let new_behavior = MarkAsReadBehavior::from_index(index);
            if new_behavior != app_state.app_prefs.mark_as_read_behavior {
                app_state.app_prefs.mark_as_read_behavior = new_behavior;
                Self::update_mark_as_read_description(cx, &self.view, new_behavior);
                app_state.app_prefs.on_mark_as_read_behavior_changed(cx);
                enqueue_popup_notification(
                    tr("Updated mark-as-read behavior.", "已更新标记为已读方式。"),
                    PopupKind::Success,
                    Some(3.0),
                );
            }
        }

        if is_shown && let Some(enabled) = self.view.check_box(cx, ids!(automatic_back_pagination_toggle)).changed(actions) {
            match persistence::save_automatic_back_pagination(enabled) {
                Ok(()) => enqueue_popup_notification(
                    tr(
                        "Updated background loading. Restart Robrix to apply it.",
                        "已更新后台加载设置，请重启 Robrix 后生效。",
                    ),
                    PopupKind::Success,
                    Some(3.0),
                ),
                Err(e) => {
                    error!("Failed to save the background loading setting. Error: {e}");
                    self.view.check_box(cx, ids!(automatic_back_pagination_toggle)).set_active(cx, !enabled, Animate::Yes);
                    enqueue_popup_notification(
                        tr("Failed to save the background loading setting.", "保存后台加载设置失败。"),
                        PopupKind::Error,
                        Some(4.0),
                    );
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
        self.view.check_box(cx, ids!(show_invites_in_unread_filters_toggle))
            .set_active(cx, prefs.show_invites_in_unread_filters, Animate::No);
        self.view.check_box(cx, ids!(automatic_back_pagination_toggle))
            .set_active(cx, persistence::load_automatic_back_pagination(), Animate::No);
    }

    /// Re-populated fields set by code, for use after an apply action reset things to DSL defaults.
    ///
    /// This is safe to call from `on_after_apply` inside `vm.with_cx_mut`.
    fn populate_safe(cx: &mut Cx, view: &View, prefs: &AppPreferences) {
        view.drop_down2(cx, ids!(mark_as_read_dropdown))
            .set_selected_item(cx, prefs.mark_as_read_behavior.to_index());
        Self::update_mark_as_read_description(cx, view, prefs.mark_as_read_behavior);
    }

    fn update_mark_as_read_description(cx: &mut Cx, view: &View, behavior: MarkAsReadBehavior) {
        view.html(cx, ids!(mark_as_read_description)).set_text(cx, mark_as_read_desc(behavior));
    }
}

impl RoomsSettingsRef {
    /// See [`RoomsSettings::populate`].
    pub fn populate(&self, cx: &mut Cx, prefs: &AppPreferences) {
        let Some(mut inner) = self.borrow_mut() else { return };
        inner.populate(cx, prefs);
    }
}
