
use makepad_widgets::*;
use matrix_sdk::ruma::OwnedUserId;

use crate::{shared::popup_list::{enqueue_popup_notification, PopupKind}, tsp::{submit_tsp_request, tsp_state_ref, TspIdentityAction, TspRequest}};

script_mod! {
    link tsp_enabled

    use mod.prelude.widgets.*
    use mod.widgets.*


    // A view that allows the user to verify a new DID and associate it
    // with a particular Matrix User ID.
    // This is currently shown as part of the UserProfileSlidingPane.
    mod.widgets.TspVerifyUser = #(TspVerifyUser::register_widget(vm)) {
        width: Fill, height: Fit
        flow: Down
        spacing: 20,

        LineH { padding: 15 }

        View {
            width: Fill, height: Fit
            flow: Down
            spacing: 10
            padding: Inset{ left: 10, right: 10, bottom: 10}

            Label {
                width: Fill, height: Fit
                flow: Flow.Right{wrap: true}
                draw_text +: {
                    text_style: USERNAME_TEXT_STYLE { font_size: 11.5 },
                    color: (COLOR_TEXT_TITLE)
                }
                text: #(crate::i18n::tr("TSP User Verification", "TSP 用户验证"))
            }

            // Content shown when this user has been verified via TSP.
            verified_tsp := View {
                visible: false,
                width: Fill, height: Fit
                flow: Down,
                spacing: 10,
                // margin: Inset{ left: 7 }

                Label {
                    width: Fill, height: Fit
                    flow: Flow.Right{wrap: true}
                    draw_text +: {
                        color: (COLOR_FG_ACCEPT_GREEN),
                        text_style: MESSAGE_TEXT_STYLE { font_size: 11 },
                    }
                    text: #(crate::i18n::tr("✅ Verified via TSP", "✅ 已通过 TSP 验证"))
                }

                tsp_did_read_only_input := RobrixTextInput {
                    is_read_only: true
                }

                remove_tsp_association_button := RobrixNegativeIconButton {
                    padding: Inset{top: 10, bottom: 10, left: 12, right: 15}
                    draw_icon.svg: (ICON_CLOSE)
                    icon_walk: Walk{width: 22, height: 16, margin: Inset{left: -5, right: -3, top: 1, bottom: -1} }
                    text: #(crate::i18n::tr("Remove TSP Association", "移除 TSP 关联"))
                }
            }


            // Content shown when this user has NOT been verified via TSP.
            unverified_tsp := View {
                visible: true,
                width: Fill, height: Fit
                flow: Down,
                spacing: 10,
                // margin: Inset{ left: 7 }

                Label {
                    width: Fill, height: Fit
                    flow: Flow.Right{wrap: true},
                    draw_text +: {
                        color: (MESSAGE_TEXT_COLOR),
                        text_style: MESSAGE_TEXT_STYLE { font_size: 11 },
                    }
                    text: #(crate::i18n::tr("Interactively verify this user by associating their TSP identity (DID) with their Matrix User ID:", "通过将对方的 TSP 身份（DID）与 Matrix 用户 ID 关联来交互式验证此用户："))
                }

                tsp_did_input := RobrixTextInput {
                    empty_text: #(crate::i18n::tr("Enter their TSP DID...", "输入对方的 TSP DID…"))
                    autocapitalize: None,
                    autocorrect: Disabled,
                    content_type: Url,
                }

                verify_user_button := RobrixPositiveIconButton {
                    padding: Inset{top: 10, bottom: 10, left: 12, right: 15}
                    draw_icon.svg: (ICON_CHECKMARK)
                    icon_walk: Walk{width: 22, height: 16, margin: Inset{left: -5, right: -3, top: 1, bottom: -1} }
                    text: #(crate::i18n::tr("Verify this user via TSP", "通过 TSP 验证此用户"))
                }
            }
        }
    }
}

/// Whether another user has been verified using TSP.
#[derive(Default)]
pub enum TspVerifiedInfo {
    #[default]
    Unverified,
    Verified {
        did: String,
    },
}

#[derive(Script, ScriptHook, Widget)]
pub struct TspVerifyUser {
    #[deref] view: View,
    /// The Matrix User ID of the other user that we want to verify.
    #[rust] user_id: Option<OwnedUserId>,
    /// Info about whether the other user has or has not been verified via TSP.
    #[rust] verified_info: TspVerifiedInfo,
}

impl Widget for TspVerifyUser {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        self.match_event(cx, event);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}
impl MatchEvent for TspVerifyUser {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        if self.view.button(cx, ids!(remove_tsp_association_button)).clicked(actions) {
            enqueue_popup_notification(
                crate::i18n::tr(
                    "Removing a TSP association is not yet implemented",
                    "暂不支持移除 TSP 关联。",
                ),
                PopupKind::Warning,
                Some(5.0),
            );
        }

        let verify_user_button = self.view.button(cx, ids!(verify_user_button));
        if verify_user_button.clicked(actions) {
            let did_input = self.view.view(cx, ids!(tsp_did_input));
            let did = did_input.text().trim().to_string();
            log!("verify_user_button was clicked. DID: {}", did);
            if did.is_empty() {
                enqueue_popup_notification(
                    crate::i18n::tr(
                        "Please enter a valid TSP DID to verify this user.",
                        "请输入有效的 TSP DID 以验证此用户。",
                    ),
                    PopupKind::Error,
                    Some(5.0),
                );
            } else if let Some(user_id) = self.user_id.clone() {
                submit_tsp_request(TspRequest::AssociateDidWithUserId { did, user_id });
                verify_user_button.set_enabled(cx, false);
                verify_user_button.set_text(cx, crate::i18n::tr("Sending request...", "正在发送请求…"));
            }
        }

        for action in actions {
            match action.downcast_ref() {
                Some(TspIdentityAction::SentDidAssociationRequest { user_id, .. })
                    if Some(user_id) == self.user_id.as_ref() =>
                {
                    verify_user_button.set_text(cx, crate::i18n::tr("Sent request!", "已发送请求！"));
                    enqueue_popup_notification(
                        if crate::i18n::is_zh() {
                            format!("已发送 TSP 验证请求。\n\n正在等待「{user_id}」响应…")
                        } else {
                            format!("Sent TSP verification request.\n\nWaiting for \"{user_id}\" to respond...")
                        },
                        PopupKind::Info,
                        Some(5.0),
                    );
                }
                Some(TspIdentityAction::ErrorSendingDidAssociationRequest { user_id, error, .. })
                    if Some(user_id) == self.user_id.as_ref() =>
                {
                    verify_user_button.set_enabled(cx, true);
                    verify_user_button.set_text(cx, crate::i18n::tr("Verify this user via TSP", "通过 TSP 验证此用户"));
                    enqueue_popup_notification(
                        if crate::i18n::is_zh() {
                            format!("向「{user_id}」发送 TSP 验证请求失败：{error}")
                        } else {
                            format!("Error sending TSP verification request to \"{user_id}\": {error}")
                        },
                        PopupKind::Error,
                        None,
                    );
                }
                Some(TspIdentityAction::ReceivedDidAssociationResponse { did, user_id, accepted })
                    if Some(user_id) == self.user_id.as_ref() =>
                {
                    if *accepted {
                        enqueue_popup_notification(
                            if crate::i18n::is_zh() {
                                format!("用户「{user_id}」已接受你的 TSP 验证请求。")
                            } else {
                                format!("User \"{user_id}\" accepted your TSP verification request.")
                            },
                            PopupKind::Success,
                            None,
                        );
                        self.verified_info = TspVerifiedInfo::Verified { did: did.clone() };
                    } else {
                        enqueue_popup_notification(
                            if crate::i18n::is_zh() {
                                format!("用户「{user_id}」已拒绝你的 TSP 验证请求。")
                            } else {
                                format!("User \"{user_id}\" rejected your TSP verification request.")
                            },
                            PopupKind::Warning,
                            None,
                        );
                    }
                    // Repopulate the content of this widget.
                    self.refresh_from_verified_info(cx);
                    self.redraw(cx);
                }
                _ => {}
            }
        }
    }
}

impl TspVerifyUser {
    /// Repopulates this widget's UI content from its inner verified info.
    fn refresh_from_verified_info(&mut self, cx: &mut Cx) {
        let verified_tsp_view = self.view.view(cx, ids!(verified_tsp));
        let unverified_tsp_view = self.view.view(cx, ids!(unverified_tsp));
        match &self.verified_info {
            TspVerifiedInfo::Verified { did } => {
                verified_tsp_view.set_visible(cx, true);
                unverified_tsp_view.set_visible(cx, false);
                verified_tsp_view.text_input(cx, ids!(tsp_did_read_only_input)).set_text(cx, did);
            }
            TspVerifiedInfo::Unverified => {
                verified_tsp_view.set_visible(cx, false);
                unverified_tsp_view.set_visible(cx, true);
                unverified_tsp_view.text_input(cx, ids!(tsp_did_input)).set_text(cx, "");
                let verify_user_button = unverified_tsp_view.button(cx, ids!(verify_user_button));
                verify_user_button.set_enabled(cx, true);
                verify_user_button.set_text(cx, crate::i18n::tr("Verify this user via TSP", "通过 TSP 验证此用户"));
            }
        }
    }

    fn show(&mut self, cx: &mut Cx, user_id: OwnedUserId) {
        let verified_info = tsp_state_ref().lock().unwrap()
            .get_associated_did(&user_id)
            .map_or(
                TspVerifiedInfo::Unverified,
                |did| TspVerifiedInfo::Verified { did: did.to_string() },
            );

        self.verified_info = verified_info;
        self.user_id = Some(user_id);
        self.refresh_from_verified_info(cx);
    }
}

impl TspVerifyUserRef {
    pub fn show(&self, cx: &mut Cx, user_id: OwnedUserId) {
        let Some(mut inner) = self.borrow_mut() else { return };
        inner.show(cx, user_id);
    }
}
