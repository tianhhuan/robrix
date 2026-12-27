use std::{borrow::Cow, cell::RefCell};

use makepad_widgets::*;
use matrix_sdk::{encryption::verification::Verification, ruma::{events::key::verification::cancel::CancelCode, UserId}};
use tokio::sync::mpsc::UnboundedSender;

use crate::{app::PositiveConfirmationModalAction, i18n::{self, tr}, profile::user_profile_cache, shared::confirmation_modal::ConfirmationModalContent, utils::explain_matrix_error, verification::{VerificationAction, VerificationRequestActionState, VerificationUserResponse}};

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*


    mod.widgets.VerificationEmojiCell = View {
        width: Fit, height: Fit
        flow: Down
        align: Align{x: 0.5}
        padding: Inset{top: 6, right: 6, bottom: 6, left: 6}
        spacing: 4

        symbol := Label {
            width: 72, height: Fit
            align: Align{x: 0.5}
            draw_text +: {
                text_style: REGULAR_TEXT {font_size: 30},
                color: (COLOR_TEXT_BODY)
            }
        }
        description := Label {
            width: 72, height: Fit
            flow: Flow.Right{wrap: true}
            align: Align{x: 0.5}
            draw_text +: {
                text_style: REGULAR_TEXT {font_size: 9},
                color: (COLOR_TEXT_BODY)
            }
        }
    }

    mod.widgets.VerificationModal = set_type_default() do #(VerificationModal::register_widget(vm)) {
        ..mod.widgets.SmallModal

        title := ModalTitle {
            text: #(tr("Verification Request", "验证请求"))
        }

        body := ModalBody {}

        // SAS V1 always produces exactly 7 emojis.
        emojis_view := View {
            width: Fill, height: Fit
            flow: Flow.Right{wrap: true}
            align: Align{x: 0.5}
            spacing: 10
            margin: Inset{top: 15, bottom: 5}
            visible: false

            emoji0 := mod.widgets.VerificationEmojiCell {}
            emoji1 := mod.widgets.VerificationEmojiCell {}
            emoji2 := mod.widgets.VerificationEmojiCell {}
            emoji3 := mod.widgets.VerificationEmojiCell {}
            emoji4 := mod.widgets.VerificationEmojiCell {}
            emoji5 := mod.widgets.VerificationEmojiCell {}
            emoji6 := mod.widgets.VerificationEmojiCell {}
        }

        buttons_view := ModalButtonsRow {
            cancel_button := RobrixNegativeIconButton {
                align: Align{x: 0.5, y: 0.5}
                padding: 15,
                draw_icon.svg: (ICON_FORBIDDEN)
                icon_walk: Walk{width: 16, height: 16, margin: Inset{left: -2, right: -1} }
                text: #(tr("Cancel", "取消"))
            }

            accept_button := RobrixPositiveIconButton {
                align: Align{x: 0.5, y: 0.5}
                padding: 15,
                draw_icon.svg: (ICON_CHECKMARK)
                icon_walk: Walk{width: 16, height: 16, margin: Inset{left: -2, right: -1} }
                text: #(tr("Yes", "是"))
            }
        }
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct VerificationModal {
    #[deref] view: View,
    #[rust] state: Option<VerificationRequestActionState>,
    /// Whether the modal is in a "final" state,
    /// meaning that the verification process has ended
    /// and that any further interaction with it should close the modal.
    #[rust(false)] is_final: bool,
    /// Whether the emoji/decimal comparison is currently being shown,
    /// which deetermines what the cancel button text shows.
    #[rust(false)] is_comparing_keys: bool,
}

/// Actions emitted by the `VerificationModal`.
#[derive(Clone, Copy, Debug)]
pub enum VerificationModalAction {
    Close,
}

impl Widget for VerificationModal {
    fn handle_event(&mut self, cx: &mut Cx, event: &Event, scope: &mut Scope) {
        self.view.handle_event(cx, event, scope);
        self.widget_match_event(cx, event, scope);
    }

    fn draw_walk(&mut self, cx: &mut Cx2d, scope: &mut Scope, walk: Walk) -> DrawStep {
        self.view.draw_walk(cx, scope, walk)
    }
}

impl WidgetMatchEvent for VerificationModal {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions, _scope: &mut Scope) {
        let accept_button = self.button(cx, ids!(accept_button));
        let cancel_button = self.button(cx, ids!(cancel_button));

        let cancel_button_clicked = cancel_button.clicked(actions);
        let modal_dismissed = actions
            .iter()
            .any(|a| matches!(a.downcast_ref(), Some(ModalAction::Dismissed)));

        if cancel_button_clicked || modal_dismissed {
            if let Some(state) = self.state.as_ref() {
                // Clicking "no" should send a key mismatch response,
                // but dismissing the modal should just cancel the verification.
                let response = if self.is_comparing_keys && cancel_button_clicked {
                    VerificationUserResponse::Mismatch
                } else {
                    VerificationUserResponse::Cancel
                };
                let _ = state.response_sender.send(response);
            }
            self.reset_state();

            // If the modal was dismissed by clicking outside of it, we MUST NOT emit
            // a `VerificationModalAction::Close` action, as that would cause
            // an infinite action feedback loop.
            if !modal_dismissed {
                cx.action(VerificationModalAction::Close);
            }
        }

        if accept_button.clicked(actions) {
            if self.is_final {
                cx.action(VerificationModalAction::Close);
                self.reset_state();
            } else if let Some(state) = self.state.as_ref() {
                let _ = state.response_sender.send(VerificationUserResponse::Accept);
                self.is_comparing_keys = false;
                accept_button.set_enabled(cx, false);
            }
        }

        let mut needs_redraw = false;
        for action in actions {
            // `VerificationAction`s come from a background thread, so they are NOT widget actions.
            if let Some(verification_action) = action.downcast_ref::<VerificationAction>() {
                // `RequestReceived` is handled by the top-level app.
                if matches!(verification_action, VerificationAction::RequestReceived(_)) {
                    continue;
                }
                // The emoji grid is hidden by default and only shown during emoji verification.
                self.view.view(cx, ids!(emojis_view)).set_visible(cx, false);
                match verification_action {
                    VerificationAction::RequestCancelled(cancel_info) => {
                        let text: Cow<'static, str> = match cancel_info.cancel_code() {
                            CancelCode::Timeout => Cow::from(tr(
                                "The verification process timed out.\n\n\
                                Each step must be completed fairly quickly. Try again.",
                                "验证过程已超时。\n\n\
                                每个步骤都需要在较短时间内完成，请重试。",
                            )),
                            CancelCode::Accepted => Cow::from(tr(
                                "You handled this request on a different device.",
                                "你已在其他设备上处理此请求。",
                            )),
                            CancelCode::MismatchedSas => Cow::from(tr(
                                "The emoji did not match, so nothing was verified.\n\n\
                                If you're sure you compared them correctly, your connection may be compromised.",
                                "表情符号不匹配，因此未能完成验证。\n\n\
                                如果你确认比对无误，你的连接可能存在风险。",
                            )),
                            CancelCode::User if cancel_info.cancelled_by_us() => Cow::from(tr(
                                "Verification was cancelled on this device.\n\n\
                                You might have started another verification request jointly, \
                                or there was a different Matrix error. Please try again.",
                                "此设备已取消验证。\n\n\
                                可能同时发起了另一个验证请求，或发生了其他 Matrix 错误，请重试。",
                            )),
                            CancelCode::User => Cow::from(tr(
                                "Verification was cancelled on the other device.",
                                "对方设备已取消验证。",
                            )),
                            _ => if i18n::is_zh() {
                                Cow::from(format!(
                                    "验证已被{}取消：{}",
                                    if cancel_info.cancelled_by_us() { "此设备" } else { "其他设备" },
                                    cancel_info.reason(),
                                ))
                            } else {
                                Cow::from(format!(
                                    "Verification was cancelled by {}: {}",
                                    if cancel_info.cancelled_by_us() { "this device" } else { "another device" },
                                    cancel_info.reason(),
                                ))
                            },
                        };
                        self.label(cx, ids!(body)).set_text(cx, &text);
                        self.transition_to_final_state(cx, &accept_button, &cancel_button);
                    }

                    VerificationAction::RequestAccepted => {
                        self.label(cx, ids!(body)).set_text(
                            cx,
                            tr(
                                "You successfully accepted the verification request.\n\n\
                                Waiting for the other device to agree on verification methods…",
                                "你已接受验证请求。\n\n\
                                正在等待对方设备确认验证方式…",
                            ),
                        );
                        self.transition_to_waiting_state(cx, &accept_button, &cancel_button);
                    }

                    VerificationAction::RequestAcceptError(error) => {
                        let msg = if i18n::is_zh() {
                            format!(
                                "接受验证请求失败：{}\n\n请重新尝试验证。",
                                explain_matrix_error(error),
                            )
                        } else {
                            format!(
                                "Error accepting verification request: {}\n\n\
                                Please try the verification process again.",
                                explain_matrix_error(error),
                            )
                        };
                        self.label(cx, ids!(body)).set_text(cx, &msg);
                        self.transition_to_final_state(cx, &accept_button, &cancel_button);
                    }

                    VerificationAction::RequestCancelError(error) => {
                        let msg = if i18n::is_zh() {
                            format!("取消验证请求失败：{}", explain_matrix_error(error))
                        } else {
                            format!("Error cancelling verification request: {}", explain_matrix_error(error))
                        };
                        self.label(cx, ids!(body)).set_text(cx, &msg);
                        self.transition_to_final_state(cx, &accept_button, &cancel_button);
                    }

                    VerificationAction::RequestTransitionedToUnsupportedMethod(method) => {
                        let method_name = match method {
                            Verification::SasV1(_) => tr("Short Authentication String", "短认证字符串（SAS）"),
                            // Verification::QrV1(_) => "QR Code",
                            _other => tr("Unknown", "未知"),
                        };
                        let msg = if i18n::is_zh() {
                            format!("验证请求切换到了不支持的方式：{method_name}\n\n请重新尝试验证。")
                        } else {
                            format!(
                                "Verification request transitioned to unsupported method: {method_name}\n\nPlease try the verification process again."
                            )
                        };
                        self.label(cx, ids!(body)).set_text(cx, &msg);
                        self.transition_to_final_state(cx, &accept_button, &cancel_button);
                    }

                    VerificationAction::SasAccepted(_accepted_protocols) => {
                        self.label(cx, ids!(body)).set_text(
                            cx,
                            tr(
                                "Both sides have accepted the same verification method(s).\n\n\
                                Waiting for both devices to exchange keys…",
                                "双方已同意使用相同的验证方式。\n\n\
                                正在等待双方设备交换密钥…",
                            ),
                        );
                        self.transition_to_waiting_state(cx, &accept_button, &cancel_button);
                    }

                    VerificationAction::KeysExchanged { emojis, decimals } => {
                        if let Some(emoji_list) = emojis {
                            self.label(cx, ids!(body)).set_text(
                                cx,
                                tr(
                                    "Keys have been exchanged. Please verify the following emoji:\n\n\
                                    Do the emoji names match?",
                                    "密钥交换已完成，请核对以下表情符号：\n\n\
                                    双方显示的表情符号是否一致？",
                                ),
                            );
                            let emoji_cell_paths: &[&[LiveId]] = ids_array!(
                                emoji0,
                                emoji1,
                                emoji2,
                                emoji3,
                                emoji4,
                                emoji5,
                                emoji6,
                            );
                            for (emoji, cell) in emoji_list.emojis.iter().zip(
                                self.view_set(cx, emoji_cell_paths).iter()
                            ) {
                                cell.label(cx, ids!(symbol)).set_text(cx, emoji.symbol);
                                cell.label(cx, ids!(description)).set_text(cx, emoji.description);
                            }
                            self.view.view(cx, ids!(emojis_view)).set_visible(cx, true);
                        } else {
                            let text = if i18n::is_zh() {
                                format!(
                                    "密钥交换已完成，请核对以下数字：\n\
                                    \n   {}\n   {}\n   {}\n\n\
                                    这些数字是否一致？",
                                    decimals.0, decimals.1, decimals.2,
                                )
                            } else {
                                format!(
                                    "Keys have been exchanged. Please verify the following numbers:\n\
                                    \n   {}\n   {}\n   {}\n\n\
                                    Do these number keys match?",
                                    decimals.0, decimals.1, decimals.2,
                                )
                            };
                            self.label(cx, ids!(body)).set_text(cx, &text);
                        }
                        self.is_final = false;
                        self.is_comparing_keys = true;
                        accept_button.set_visible(cx, true);
                        accept_button.set_enabled(cx, true);
                        accept_button.set_text(cx, tr("Yes", "是"));
                        cancel_button.set_text(cx, tr("No", "否"));
                        cancel_button.set_enabled(cx, true);
                        cancel_button.set_visible(cx, true);
                    }

                    VerificationAction::SasConfirmed => {
                        self.label(cx, ids!(body)).set_text(
                            cx,
                            tr(
                                "You successfully confirmed the Short Auth String keys.\n\n\
                                Waiting for the other device to confirm…",
                                "你已确认短认证字符串密钥。\n\n\
                                正在等待对方设备确认…",
                            ),
                        );
                        self.transition_to_waiting_state(cx, &accept_button, &cancel_button);
                    }

                    VerificationAction::SasConfirmationError(error) => {
                        let msg = if i18n::is_zh() {
                            format!("确认密钥失败：{}\n\n请重新尝试验证。", explain_matrix_error(error))
                        } else {
                            format!("Error confirming keys: {}\n\nPlease retry the verification process.", explain_matrix_error(error))
                        };
                        self.label(cx, ids!(body)).set_text(cx, &msg);
                        self.transition_to_final_state(cx, &accept_button, &cancel_button);
                    }

                    VerificationAction::RequestCompleted => {
                        let text = match self.state.as_ref().map(|state| &state.request) {
                            Some(request) if !request.is_self_verification() => {
                                let name = get_user_name_and_id(cx, request.other_user_id());
                                if i18n::is_zh() {
                                    Cow::from(format!("验证成功！\n\n{name} 现已通过验证。"))
                                } else {
                                    Cow::from(format!("Verification completed successfully!\n\n{name} is now verified."))
                                }
                            }
                            _ => Cow::from(tr(
                                "Verification completed successfully!\n\n\
                                Now you can send and receive encrypted messages, \
                                and everyone you chat with can trust this device is yours.",
                                "验证成功！\n\n\
                                现在你可以收发加密消息，其他联系人也可以确认此设备属于你。",
                            )),
                        };
                        self.label(cx, ids!(body)).set_text(cx, &text);
                        self.transition_to_final_state(cx, &accept_button, &cancel_button);
                    }

                    // Skipped above. Listed explicitly instead of a `_` catch-all so that a
                    // new action variant is a compile error here rather than a silent no-op.
                    VerificationAction::RequestReceived(_) => { }
                }
                // If we received a `VerificationAction`, we need to redraw the modal content.
                needs_redraw = true;
            }
        }

        if needs_redraw {
            self.redraw(cx);
        }
    }
}

impl VerificationModal {
    fn reset_state(&mut self) {
        self.state = None;
        self.is_final = false;
        self.is_comparing_keys = false;
    }

    /// The verification flow is waiting on another device.
    fn transition_to_waiting_state(&mut self, cx: &mut Cx, accept_button: &ButtonRef, cancel_button: &ButtonRef) {
        self.is_final = false;
        self.is_comparing_keys = false;
        accept_button.set_enabled(cx, false);
        accept_button.set_text(cx, tr("Waiting…", "等待中…"));
        cancel_button.set_text(cx, tr("Cancel", "取消"));
        cancel_button.set_enabled(cx, true);
        cancel_button.set_visible(cx, true);
    }

    /// The verification flow is in its final state.
    fn transition_to_final_state(&mut self, cx: &mut Cx, accept_button: &ButtonRef, cancel_button: &ButtonRef) {
        accept_button.set_visible(cx, true);
        accept_button.set_enabled(cx, true);
        accept_button.set_text(cx, tr("Okay", "确定"));
        cancel_button.set_visible(cx, false);
        self.is_final = true;
        self.is_comparing_keys = false;
    }

    fn initialize_with_data(
        &mut self,
        cx: &mut Cx,
        state: VerificationRequestActionState,
    ) {
        log!("Initializing verification modal with state: {:?}", state);
        let request = &state.request;
        // `we_started` means this is an outgoing request we just sent, so we don't need
        // to accept it, but rather just wait for another device to accept & respond.
        let we_started = request.we_started();
        let prompt_text = if we_started && request.is_self_verification() {
            Cow::from(tr(
                "We just sent a verification request to your other logged-in devices.\n\n\
                Accept the request on another device to continue…",
                "已向你其他已登录的设备发送验证请求。\n\n\
                请在另一台设备上接受请求以继续…",
            ))
        } else if we_started {
            let name = get_user_name_and_id(cx, request.other_user_id());
            if i18n::is_zh() {
                format!("已向 {name} 发送验证请求。\n\n正在等待对方接受…").into()
            } else {
                format!("We just sent a verification request to {name}.\n\n\
                    Waiting for them to accept it…").into()
            }
        } else if request.is_self_verification() {
            Cow::from(tr("Do you wish to verify your own device?", "是否要验证你自己的设备？"))
        } else {
            let name = get_user_name_and_id(cx, request.other_user_id());
            if i18n::is_zh() {
                format!("是否要验证 {name}？").into()
            } else {
                format!("Do you wish to verify {name}?").into()
            }
        };
        self.label(cx, ids!(body)).set_text(cx, &prompt_text);
        self.view.view(cx, ids!(emojis_view)).set_visible(cx, false);

        let accept_button = self.button(cx, ids!(accept_button));
        let cancel_button = self.button(cx, ids!(cancel_button));
        accept_button.set_text(cx, tr("Yes", "是"));
        accept_button.set_enabled(cx, !we_started);
        accept_button.set_visible(cx, !we_started);
        cancel_button.set_text(cx, tr("Cancel", "取消"));
        cancel_button.set_enabled(cx, true);
        cancel_button.set_visible(cx, true);

        self.state = Some(state);
        self.is_final = false;
        self.is_comparing_keys = false;
    }
}

impl VerificationModalRef {
    pub fn initialize_with_data(
        &self,
        cx: &mut Cx, 
        state: VerificationRequestActionState,
    ) {
        if let Some(mut inner) = self.borrow_mut() {
            inner.initialize_with_data(cx, state);
        }
    }
}

/// Asks the user whether we should create a DM room with the given user,
/// which we need in order to send them a verification request.
pub fn show_dm_room_creation_confirmation(
    cx: &mut Cx,
    user_id: &UserId,
    response_sender: &UnboundedSender<VerificationUserResponse>,
) {
    let accept_sender = response_sender.clone();
    let cancel_sender = response_sender.clone();
    let name = get_user_name_and_id(cx, user_id);
    let body_text = if i18n::is_zh() {
        format!(
            "验证 {name} 需要与对方建立私聊房间，但你目前还没有。\n\n\
            是否现在创建私聊房间？"
        )
    } else {
        format!(
            "Verifying {name} requires a direct message room with them, but you don't have one yet.\n\n\
            Would you like to create one now?"
        )
    };
    cx.action(PositiveConfirmationModalAction::Show(RefCell::new(Some(ConfirmationModalContent {
        title_text: tr("Create New Direct Message", "创建新私聊").into(),
        body_text: body_text.into(),
        accept_button_text: Some(tr("Create DM", "创建私聊").into()),
        on_accept_clicked: Some(Box::new(move |_cx| { let _ = accept_sender.send(VerificationUserResponse::Accept); })),
        on_cancel_clicked: Some(Box::new(move |_cx| { let _ = cancel_sender.send(VerificationUserResponse::Cancel); })),
        ..Default::default()
    }))));
}

/// Returns the given user's display name and user ID, or just their user ID if we don't know their name.
fn get_user_name_and_id(cx: &mut Cx, user_id: &UserId) -> String {
    match user_profile_cache::get_user_display_name_for_room(cx, user_id.to_owned(), None, false).as_deref() {
        Some(name) if !name.is_empty() => format!("{name} ({user_id})"),
        _ => user_id.to_string(),
    }
}
