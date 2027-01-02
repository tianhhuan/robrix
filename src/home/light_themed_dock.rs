use makepad_widgets::*;

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*

    mod.widgets.RobrixSplitter = Splitter {
        size: 3.0
        // The narrowest the rooms sidebar can get while still fitting an avatar and its unread badge.
        min_vertical: 76

        draw_bg +: {
            color: COLOR_PANE_DIVIDER
            color_hover: COLOR_ACTIVE_PRIMARY
            color_drag: COLOR_ACTIVE_PRIMARY
            color_bg: COLOR_SIDEBAR_BG
            color_grab_hover: uniform(COLOR_ACTIVE_PRIMARY)

            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)

                // Fill the splitter track with the subtle sidebar surface so there's no harsh dark seam.
                sdf.rect(0.0, 0.0, self.rect_size.x, self.rect_size.y)
                sdf.fill(self.color_bg)

                // Draw a crisp 1px hairline border (#E5E7EB), gently highlighting on hover/drag.
                let line_color = mix(
                    self.color,
                    mix(self.color_hover, self.color_drag, self.drag),
                    self.hover
                )
                let thickness = mix(1.0, 2.0, self.hover)
                if self.is_vertical > 0.5 {
                    sdf.rect(0.0, (self.rect_size.y - thickness) * 0.5, self.rect_size.x, thickness)
                } else {
                    sdf.rect((self.rect_size.x - thickness) * 0.5, 0.0, thickness, self.rect_size.y)
                }
                return sdf.fill(line_color)
            }
        }

        animator: Animator{
            hover: {
                default: @off
                off: AnimatorState{
                    from: {all: Forward {duration: 0.1}}
                    apply: {
                        draw_bg: {drag: 0.0, hover: 0.0}
                    }
                }

                on: AnimatorState{
                    from: {
                        all: Forward {duration: 0.1}
                        drag: Forward {duration: 0.01}
                    }
                    apply: {
                        draw_bg: {
                            drag: 0.0,
                            hover: snap(1.0)
                        }
                    }
                }

                drag: AnimatorState{
                    from: { all: Forward { duration: 0.1 }}
                    apply: {
                        draw_bg: {
                            drag: snap(1.0),
                            hover: 1.0
                        }
                    }
                }
            }
        }
    }

    mod.widgets.RobrixTabCloseButton = TabCloseButton {
        height: 24.0
        width: 24.0
        margin: Inset{left: -30, right: 6}
        draw_button +: {
            color: COLOR_DOCK_TAB_FG
            color_active: COLOR_DOCK_TAB_FG_ACTIVE
            color_active_unfocused: uniform(COLOR_DOCK_TAB_FG_ACTIVE_UNFOCUSED)
            color_bg_hover: uniform(COLOR_ROOM_TAB_BUTTON_BG_HOVER)
            color_bg_active_hover: uniform(COLOR_ROOM_TAB_BUTTON_BG_ACTIVE_HOVER)

            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.box(1.0, 1.0, self.rect_size.x - 2.0, self.rect_size.y - 2.0, 6.0)
                sdf.fill(mix(self.color_bg_hover, self.color_bg_active_hover, self.current) * self.hover)

                let mid = self.rect_size * 0.5
                let radius = 3.5
                sdf.move_to(mid.x - radius, mid.y - radius)
                sdf.line_to(mid.x + radius, mid.y + radius)
                sdf.move_to(mid.x - radius, mid.y + radius)
                sdf.line_to(mid.x + radius, mid.y - radius)
                let color_active = mix(self.color_active_unfocused, self.color_active, self.current)
                return sdf.stroke(mix(self.color, color_active, self.active), 1.4)
            }
        }

        animator: Animator{
            hover: {
                default: @off
                off: AnimatorState{
                    from: {all: Forward {duration: 0.1}}
                    apply: {
                        draw_button: {hover: 0.0}
                    }
                }

                on: AnimatorState{
                    cursor: MouseCursor.Hand
                    from: {all: Snap}
                    apply: {
                        draw_button: {hover: 1.0}
                    }
                }
            }
        }
    }

    mod.widgets.RobrixTab = Tab {
        width: Fit{max: FitBound.Abs(275)}
        height: Fill

        align: Align{x: 0.0, y: 0.5}
        // This padding accounts for the close button on the left of the tab
        // such that the room name label is centered.
        padding: Inset{left: 38, right: 9}
        margin: 0

        close_button: mod.widgets.RobrixTabCloseButton {}
        draw_text +: {
            text_style: theme.font_regular {font_size: 10.5}
            max_lines: 1
            text_overflow: TextOverflow.Ellipsis

            color: COLOR_DOCK_TAB_FG
            color_active: COLOR_DOCK_TAB_FG_ACTIVE
            color_active_unfocused: uniform(COLOR_DOCK_TAB_FG_ACTIVE_UNFOCUSED)
            get_color: fn() {
                let color_active = mix(self.color_active_unfocused, self.color_active, self.current)
                return self.color.mix(color_active, self.active)
            }
        }

        draw_bg +: {
            // Lightweight modern tabs: transparent inactive, crisp white pill/card active.
            color: COLOR_DOCK_TAB_BG
            color_hover: COLOR_DOCK_TAB_BG_HOVER
            color_active: COLOR_DOCK_TAB_BG_ACTIVE
            color_active_hover: uniform(COLOR_DOCK_TAB_BG_ACTIVE_HOVER)
            color_active_unfocused: uniform(COLOR_DOCK_TAB_BG_ACTIVE_UNFOCUSED)
            color_active_unfocused_hover: uniform(COLOR_DOCK_TAB_BG_ACTIVE_UNFOCUSED_HOVER)
            color_edge_active_unfocused: uniform(COLOR_DOCK_TAB_EDGE_ACTIVE_UNFOCUSED)
            border_color_active: uniform(COLOR_BORDER_SUBTLE)
            dot_color_active: uniform(COLOR_ACTIVE_PRIMARY)
            border_radius: 8.0

            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                let pad_x = 3.0
                let pad_y = 5.0
                sdf.box(
                    self.overlap_fix + pad_x,
                    pad_y,
                    self.rect_size.x - self.overlap_fix - pad_x * 2.0,
                    self.rect_size.y - pad_y * 2.0,
                    self.border_radius
                )
                let color_focused = mix(self.color_active, self.color_active_hover, self.hover)
                let color_unfocused = mix(self.color_active_unfocused, self.color_active_unfocused_hover, self.hover)
                let color_active = mix(color_unfocused, color_focused, self.current)
                let fill = self.color
                    .mix(self.color_hover, self.hover)
                    .mix(color_active, self.active)
                sdf.fill_keep(fill)

                // Subtle 1px border around the active white card tab.
                if self.active > 0.5 {
                    sdf.stroke(self.border_color_active, 1.0)
                }

                // Small brand-blue indicator dot on the bottom-center of the active focused tab.
                if self.active > 0.5 && self.current > 0.5 {
                    sdf.circle(self.rect_size.x * 0.5, self.rect_size.y - 3.0, 2.2)
                    sdf.fill(self.dot_color_active)
                }
                return sdf.result
            }
        }

        animator: Animator{
            hover: {
                default: @off
                off: AnimatorState{
                    from: {all: Forward {duration: 0.2}}
                    apply: {
                        draw_bg: {hover: 0.0}
                        draw_text: {hover: 0.0}
                    }
                }

                on: AnimatorState{
                    cursor: MouseCursor.Hand
                    from: {all: Forward {duration: 0.1}}
                    apply: {
                        draw_bg: {hover: snap(1.0)}
                        draw_text: {hover: snap(1.0)}
                    }
                }
            }

            active: {
                default: @off
                off: AnimatorState{
                    from: {all: Forward {duration: 0.3}}
                    apply: {
                        close_button: {draw_button: {active: 0.0}}
                        draw_bg: {active: 0.0}
                        draw_text: {active: 0.0}
                    }
                }

                on: AnimatorState{
                    from: {all: Snap}
                    apply: {
                        close_button: {draw_button: {active: 1.0}}
                        draw_bg: {active: 1.0}
                        draw_text: {active: 1.0}
                    }
                }
            }
        }
    }

    mod.widgets.RobrixTabBar = TabBar {
        CloseableTab := mod.widgets.RobrixTab {closeable: true}

        PermanentTab := mod.widgets.RobrixTab {closeable: false, width: Fit, padding: 9}

        RoomTab := mod.widgets.RobrixTab {
            closeable: true
            // Keep the native Tab widget's label, close button, and drag handling,
            // but reserve space within the tab for action buttons to be overlaid.
            padding: Inset {left: 38, right: 37}
        }

        draw_drag +: {
            draw_depth: 10
            color: COLOR_DOCK_TAB_BAR_BG_DRAG
        }
        draw_fill +: {
            color: COLOR_DOCK_TAB_BAR_BG
        }
        draw_bg +: {
            color: COLOR_DOCK_TAB_BAR_BG
            border_color: uniform(COLOR_BORDER_SUBTLE)
            pixel: fn() {
                let sdf = Sdf2d.viewport(self.pos * self.rect_size)
                sdf.rect(0.0, 0.0, self.rect_size.x, self.rect_size.y)
                sdf.fill(self.color)
                sdf.rect(0.0, self.rect_size.y - 1.0, self.rect_size.x, 1.0)
                sdf.fill(self.border_color)
                return sdf.result
            }
        }

        width: Fill
        height: 44.0

        scroll_bars: ScrollBarsTabs {
            show_scroll_x: true
            show_scroll_y: false
            scroll_bar_x +: {
                show_handle: false
                bar_size: 4
                use_vertical_finger_scroll: true
            }
        }
    }

    let RoomTabActionButton = mod.widgets.RoomActionButton {
        width: 30
        height: 30
        padding: 7
        icon_walk: Walk {width: 15, height: 15}
    }
    mod.widgets.RoomTabActions = View {
        width: 30
        height: Fill
        flow: Right
        align: Align {y: 0.5}
        expand_room_actions_button := RoomTabActionButton {
            draw_icon.svg: mod.widgets.ICON_CHEVRON_DOWN
        }
        collapse_room_actions_button := RoomTabActionButton {
            visible: false
            draw_icon.svg: mod.widgets.ICON_CHEVRON_UP
        }
    }

    mod.widgets.RoomTabs = mod.widgets.RoomTabsBase {
        room_tab_actions: mod.widgets.RoomTabActions {}
        dm_verification_badge: mod.widgets.UserVerificationBadge {}
        tombstone_icon: mod.widgets.TombstoneIcon { visible: true }
        tooltip_bg_color_tombstoned: (COLOR_BG_DANGER_RED_SOLID)
        tab_title_measure: mod.widgets.RobrixTab.draw_text
    }

    mod.widgets.RobrixDock = Dock {
        flow: Down

        round_corner +: {
            color: COLOR_SIDEBAR_BG
        }

        padding: 0
        drag_target_preview +: {
            draw_depth: 10.0
            color: mix(COLOR_ACTIVE_PRIMARY, COLOR_DOCK_DROP_PREVIEW_MIX, 0.5)
        }
        tab_bar: mod.widgets.RobrixTabBar {}
        splitter: mod.widgets.RobrixSplitter {}
    }
}
