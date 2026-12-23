//! RustObs UI — an OBS-style capture/streaming studio layout on GPUI 0.3.0.
//!
//! Structure mirrors the real OBSBasic main window found in the OBS source:
//!
//!   Root (window)
//!   ├─ menu bar          (File / Edit / Profile / View / Help)
//!   ├─ scenes  | sources      (top-left / top-right cards)
//!   ├─ mixer   | preview      (bottom-left / bottom-right cards)
//!   ├─ context bar         (streaming / recording / replay controls)
//!   └─ status bar          (status line + simulated metrics)
//!
//! The "Mint Night" color card lives in `theme.rs`.

use gpui::{
    AnyElement, App, ClickEvent, Context, Div, ElementId, FontWeight, Hsla, IntoElement, Render,
    SharedString, Window, div, prelude::*, px, relative,
};

use crate::state::{AppState, PROFILES, SourceKind};
use crate::theme as t;

/// Menu bar contents, OBS-style.
const MENUS: [(&str, &[&str]); 5] = [
    (
        "File",
        &[
            "Start Streaming",
            "Start Recording",
            "Replay Buffer",
            "Save Replay Buffer",
            "Stop All",
            "Profiles…",
            "Settings…",
            "Log Files…",
            "Quit",
        ],
    ),
    (
        "Edit",
        &[
            "Copy Scene",
            "Paste Scene",
            "Duplicate Scene",
            "Delete Scene",
        ],
    ),
    ("Profile", &["Default", "Work", "Game"]),
    (
        "View",
        &["Scene Panel", "Source Tree", "Audio Mixer", "Preview"],
    ),
    ("Help", &["About RustObs", "View Changelog", "Support"]),
];

/// Approximate x-offsets of each menu label (dropdown positioning).
const MENU_LEFTS: [f32; 5] = [12.0, 60.0, 104.0, 160.0, 208.0];

pub struct Root {
    pub state: AppState,
    open_menu: Option<usize>,
}

impl Root {
    pub fn new() -> Self {
        Self {
            state: AppState::new(),
            open_menu: None,
        }
    }

    /// Dispatch a menu item: `menu` = top-level index, `item` = row index.
    fn menu_action(&mut self, menu: usize, item: usize, cx: &mut Context<Self>) {
        self.open_menu = None;
        match menu {
            0 => match item {
                0 => self.state.toggle_streaming(),
                1 => self.state.toggle_recording(),
                2 => self.state.arm_replay_buffer(),
                3 => self.state.save_replay_buffer(),
                4 => self.state.stop_all(),
                5 => self.state.note("Profiles: not wired yet (v1 stub)"),
                6 => self.state.note("Settings: not wired yet (v1 stub)"),
                7 => self.state.note("Log files: not wired yet (v1 stub)"),
                8 => cx.quit(),
                _ => {}
            },
            1 => self.state.note(match item {
                0 => "Scene copied (v1 stub)",
                1 => "Nothing to paste",
                2 => "Scene duplicated (v1 stub)",
                _ => "Scene deleted (v1 stub)",
            }),
            2 => self.state.select_profile(item),
            3 => match item {
                0 => self.state.show_scenes = !self.state.show_scenes,
                1 => self.state.show_sources = !self.state.show_sources,
                2 => self.state.show_mixer = !self.state.show_mixer,
                _ => self.state.show_preview = !self.state.show_preview,
            },
            _ => self.state.note(match item {
                0 => "RustObs 0.1.0 — built with GPUI (Mint Night card)",
                1 => "No changelog yet",
                _ => "Support coming soon",
            }),
        }
    }

    fn set_volume(&mut self, i: usize, delta: f32) {
        if let Some(src) = self
            .state
            .scene_mut()
            .and_then(|scene| scene.sources.get_mut(i))
        {
            src.volume = (src.volume + delta).clamp(0.0, 1.0);
        }
    }

    fn toggle_mute(&mut self, i: usize) {
        if let Some(src) = self
            .state
            .scene_mut()
            .and_then(|scene| scene.sources.get_mut(i))
        {
            src.muted = !src.muted;
        }
    }

    fn toggle_solo(&mut self, i: usize) {
        if let Some(src) = self
            .state
            .scene_mut()
            .and_then(|scene| scene.sources.get_mut(i))
        {
            src.solo = !src.solo;
        }
    }
}

// ===========================================================================
// Rendering
// ===========================================================================

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(t::BG_WINDOW)
            .child(self.menu_bar(cx))
            .child(self.panels(cx))
            .child(self.context_bar(cx))
            .child(self.status_bar())
    }
}

impl Root {
    // ---- menu bar ---------------------------------------------------------

    fn menu_bar(&mut self, cx: &mut Context<Self>) -> Div {
        let open = self.open_menu;

        let mut bar = div()
            .flex()
            .items_center()
            .gap_x_2()
            .px_2()
            .py_1()
            .bg(t::BG_PANEL)
            .border_b_1()
            .border_color(t::BORDER)
            .relative();

        // Brand chip first (OBS shows the app name in the tray; we show it here)
        bar = bar.child(
            div()
                .px_2()
                .rounded_md()
                .bg(t::ACCENT)
                .text_color(t::ACCENT_TEXT)
                .text_sm()
                .font_weight(FontWeight(700.0))
                .child("RustObs"),
        );

        for (i, (label, _items)) in MENUS.iter().enumerate() {
            let active = open == Some(i);
            let toggle = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
                root.open_menu = if root.open_menu == Some(i) {
                    None
                } else {
                    Some(i)
                };
                cx.notify();
            });
            bar = bar.child(
                div()
                    .px_2()
                    .py_0p5()
                    .rounded_md()
                    .text_sm()
                    .cursor_pointer()
                    .bg(if active { t::BG_ROW } else { t::TRANSPARENT })
                    .text_color(if active { t::ACCENT } else { t::TEXT })
                    .child(*label)
                    .id(format!("menu-{i}"))
                    .on_click(toggle),
            );
        }

        if let Some(mi) = open {
            bar = bar.child(self.menu_panel(mi, cx));
        }

        bar
    }

    fn menu_panel(&mut self, mi: usize, cx: &mut Context<Self>) -> Div {
        let items = MENUS[mi].1;

        let mut rows = div().flex().flex_col().gap_y_0p5();
        for (i, label) in items.iter().enumerate() {
            // Separator lines where OBS has them (File menu: before Profiles, before Quit)
            if mi == 0 && (i == 5 || i == 8) {
                rows = rows.child(div().h(px(1.)).bg(t::BORDER).m_1());
            }

            // Markers: view toggles show a check, profiles show a dot
            let marker = if mi == 3 {
                let on = match i {
                    0 => self.state.show_scenes,
                    1 => self.state.show_sources,
                    2 => self.state.show_mixer,
                    _ => self.state.show_preview,
                };
                if on { "✓ " } else { "   " }
            } else if mi == 2 {
                if i == self.state.profile_index {
                    "● "
                } else {
                    "   "
                }
            } else {
                "   "
            };

            let action = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
                root.menu_action(mi, i, cx);
                cx.notify();
            });
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .px_2()
                    .py_0p5()
                    .rounded_md()
                    .text_sm()
                    .cursor_pointer()
                    .text_color(t::TEXT)
                    .child(format!("{marker}{label}"))
                    .id(format!("item-{mi}-{i}"))
                    .on_click(action),
            );
        }

        div()
            .absolute()
            .top(px(30.))
            .left(px(MENU_LEFTS[mi.min(MENU_LEFTS.len() - 1)]))
            .w(px(230.))
            .p_1()
            .bg(t::BG_ROW)
            .border_1()
            .border_color(t::BORDER)
            .rounded_lg()
            .child(rows)
    }

    // ---- main panel grid (scenes | sources / mixer | preview) -----------

    fn panels(&mut self, cx: &mut Context<Self>) -> Div {
        let scenes = if self.state.show_scenes {
            self.scenes_card(cx).into_any_element()
        } else {
            div().hidden().into_any_element()
        };
        let sources = if self.state.show_sources {
            self.sources_card(cx).into_any_element()
        } else {
            div().hidden().into_any_element()
        };
        let mixer = if self.state.show_mixer {
            self.mixer_card(cx).into_any_element()
        } else {
            div().hidden().into_any_element()
        };
        let preview = if self.state.show_preview {
            self.preview_card().into_any_element()
        } else {
            div().hidden().into_any_element()
        };

        div()
            .flex()
            .flex_1()
            .flex_col()
            .gap_2()
            .p_2()
            .child(div().flex().flex_1().gap_2().child(scenes).child(sources))
            .child(div().flex().flex_1().gap_2().child(mixer).child(preview))
    }

    /// The shared card shell: panel bg, hairline border, title strip.
    fn card_shell(title: impl Into<SharedString>) -> Div {
        div()
            .flex()
            .flex_1()
            .flex_col()
            .bg(t::BG_PANEL)
            .border_1()
            .border_color(t::BORDER)
            .rounded_lg()
            .overflow_hidden()
            .child(
                div()
                    .flex()
                    .items_center()
                    .px_3()
                    .py_1()
                    .text_color(t::TEXT_DIM)
                    .text_xs()
                    .child(title.into()),
            )
    }

    // ---- scenes card -----------------------------------------------------

    fn scenes_card(&mut self, cx: &mut Context<Self>) -> Div {
        let active = self.state.active_scene;
        let mut list = div().flex().flex_1().flex_col().gap_y_1().p_2();

        for (i, scene) in self.state.scenes.iter().enumerate() {
            let name = scene.name.clone();
            let is_active = i == active;

            let select = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
                root.state.select_scene(i);
                cx.notify();
            });
            let remove = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
                root.state.remove_scene(i);
                cx.notify();
            });

            // Row is NOT clickable; the name half selects, the × removes.
            // (GPUI click events bubble, so nested clickables would double-fire.)
            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_x_1()
                    .rounded_md()
                    .p_1()
                    .bg(if is_active {
                        t::BG_ROW_ACTIVE
                    } else {
                        t::BG_ROW
                    })
                    .border_1()
                    .border_color(if is_active { t::ACCENT } else { t::BORDER })
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .items_center()
                            .gap_x_1()
                            .cursor_pointer()
                            .child(text(
                                div(),
                                "●",
                                if is_active { t::ACCENT } else { t::TEXT_DIM },
                            ))
                            .child(text(
                                div(),
                                name,
                                if is_active { t::ACCENT } else { t::TEXT },
                            ))
                            .id(format!("scene-{i}-sel"))
                            .on_click(select),
                    )
                    .child(
                        div()
                            .w_4()
                            .h_4()
                            .rounded_full()
                            .cursor_pointer()
                            .bg(t::DANGER)
                            .flex()
                            .justify_center()
                            .items_center()
                            .text_xs()
                            .text_color(t::ACCENT_TEXT)
                            .child("×")
                            .id(format!("scene-{i}-rm"))
                            .on_click(remove),
                    ),
            );
        }

        let add = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
            root.state.add_scene();
            cx.notify();
        });

        Self::card_shell("SCENES").child(
            div().flex().flex_1().flex_col().child(list).child(
                div().flex().gap_x_1().p_2().child(
                    div()
                        .px_2()
                        .py_0p5()
                        .rounded_md()
                        .bg(t::ACCENT)
                        .text_color(t::ACCENT_TEXT)
                        .text_sm()
                        .cursor_pointer()
                        .child("+ Add scene")
                        .id("add-scene")
                        .on_click(add),
                ),
            ),
        )
    }

    // ---- sources card ----------------------------------------------------

    fn sources_card(&mut self, cx: &mut Context<Self>) -> Div {
        let scene = self.state.scene().cloned().unwrap_or_default();
        let active_source = self.state.active_source;

        let mut list = div().flex().flex_1().flex_col().gap_y_1().p_2();

        for (i, src) in scene.sources.iter().enumerate() {
            let name = src.name.clone();
            let glyph = src.kind.glyph().to_string();
            let is_active = active_source == Some(i);
            let audio = matches!(src.kind, SourceKind::AudioInput | SourceKind::AudioOutput);

            let select = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
                root.state.select_source(i);
                cx.notify();
            });
            let remove = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
                root.state.remove_source(i);
                cx.notify();
            });

            let mut name_part = div()
                .flex()
                .flex_1()
                .items_center()
                .gap_x_1()
                .cursor_pointer()
                .child(text(div(), glyph, t::TEXT_DIM))
                .child(text(
                    div(),
                    name,
                    if is_active { t::ACCENT } else { t::TEXT },
                ))
                .id(format!("src-{i}-sel"))
                .on_click(select);
            if audio {
                name_part = name_part.child(text(div(), "♪", t::METER_HOT));
            }

            list = list.child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap_x_1()
                    .rounded_md()
                    .p_1()
                    .bg(if is_active {
                        t::BG_ROW_ACTIVE
                    } else {
                        t::BG_ROW
                    })
                    .border_1()
                    .border_color(if is_active { t::ACCENT } else { t::BORDER })
                    .child(name_part)
                    .child(
                        div()
                            .w_4()
                            .h_4()
                            .rounded_full()
                            .cursor_pointer()
                            .bg(t::DANGER)
                            .flex()
                            .justify_center()
                            .items_center()
                            .text_xs()
                            .text_color(t::ACCENT_TEXT)
                            .child("×")
                            .id(format!("src-{i}-rm"))
                            .on_click(remove),
                    ),
            );
        }

        let add = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
            root.state.add_source();
            cx.notify();
        });

        Self::card_shell(format!("SOURCES · {}", scene.name)).child(
            div()
                .flex()
                .flex_1()
                .flex_col()
                .child(if scene.sources.is_empty() {
                    div()
                        .flex()
                        .flex_1()
                        .justify_center()
                        .items_center()
                        .child(text(div(), "No sources yet", t::TEXT_DIM))
                } else {
                    list
                })
                .child(
                    div().flex().gap_x_1().p_2().child(
                        div()
                            .px_2()
                            .py_0p5()
                            .rounded_md()
                            .bg(t::ACCENT)
                            .text_color(t::ACCENT_TEXT)
                            .text_sm()
                            .cursor_pointer()
                            .child("+ Add source")
                            .id("add-source")
                            .on_click(add),
                    ),
                ),
        )
    }

    // ---- mixer card ------------------------------------------------------

    fn mixer_card(&mut self, cx: &mut Context<Self>) -> Div {
        let scene = self.state.scene().cloned().unwrap_or_default();

        let mut rows = div().flex().flex_1().flex_col().gap_y_2().p_2();

        for (i, src) in scene.sources.iter().enumerate() {
            let name = src.name.clone();
            let glyph = src.kind.glyph().to_string();
            let level = self.state.meter_level(i);
            let pct = (level * 100.0).clamp(0.0, 100.0);
            let hot = level > 0.80;
            let muted = src.muted;
            let solo = src.solo;

            let vol_down = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
                root.set_volume(i, -0.1);
                cx.notify();
            });
            let vol_up = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
                root.set_volume(i, 0.1);
                cx.notify();
            });
            let mute = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
                root.toggle_mute(i);
                cx.notify();
            });
            let solo_click = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
                root.toggle_solo(i);
                cx.notify();
            });

            rows = rows.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_y_1()
                    .rounded_lg()
                    .bg(t::BG_ROW)
                    .border_1()
                    .border_color(t::BORDER)
                    .p_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .gap_x_1()
                                    .child(text(div(), glyph, t::TEXT_DIM))
                                    .child(text(div(), name, t::TEXT)),
                            )
                            .child(text(div(), format!("{pct:.0}%"), t::TEXT_DIM)),
                    )
                    .child(
                        // Level meter: track + fill
                        div()
                            .w_full()
                            .h(px(6.))
                            .rounded_full()
                            .overflow_hidden()
                            .bg(t::BG_TRACK)
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(pct / 100.0))
                                    .rounded_full()
                                    .bg(if hot { t::METER_HOT } else { t::METER }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .gap_x_1()
                                    .child(pill(format!("mix-{i}-m"), "M", muted, t::DANGER, mute))
                                    .child(pill(
                                        format!("mix-{i}-s"),
                                        "S",
                                        solo,
                                        t::AMBER,
                                        solo_click,
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap_x_1()
                                    .child(pill_volume(format!("mix-{i}-v-"), "−", vol_down))
                                    .child(pill_volume(format!("mix-{i}-v+"), "+", vol_up)),
                            ),
                    ),
            );
        }

        Self::card_shell("AUDIO MIXER").child(div().flex().flex_1().flex_col().child(
            if scene.sources.is_empty() {
                div()
                    .flex()
                    .flex_1()
                    .justify_center()
                    .items_center()
                    .child(text(div(), "Nothing to mix", t::TEXT_DIM))
            } else {
                rows
            },
        ))
    }

    // ---- preview card ----------------------------------------------------

    fn preview_card(&mut self) -> Div {
        let scene = self.state.scene().cloned().unwrap_or_default();
        let active_idx = self.state.active_source.unwrap_or(0);
        let active = scene
            .sources
            .get(active_idx.min(scene.sources.len().saturating_sub(1)));

        let center_label = match active {
            Some(src) => format!("{} · {}", src.kind.glyph(), src.name),
            None => "No source selected".to_string(),
        };
        let state_line = if self.state.streaming {
            format!(
                "LIVE {} · RustObs Live",
                AppState::fmt_secs(self.state.stream_secs())
            )
        } else if self.state.recording {
            format!("REC {}", AppState::fmt_secs(self.state.record_secs()))
        } else if self.state.replay_armed {
            "Replay buffer armed".to_string()
        } else {
            "Idle".to_string()
        };
        let state_color = if self.state.streaming {
            t::ACCENT
        } else if self.state.recording {
            t::AMBER
        } else {
            t::TEXT_DIM
        };

        Self::card_shell("PREVIEW").child(
            div()
                .flex()
                .flex_1()
                .justify_center()
                .items_center()
                .p_2()
                .child(
                    // The "video canvas" (16:9) with safe-area corners
                    div()
                        .flex()
                        .flex_1()
                        .aspect_ratio(16.0 / 9.0)
                        .justify_center()
                        .items_center()
                        .relative()
                        .overflow_hidden()
                        .rounded_lg()
                        .bg(t::BG_PREVIEW)
                        .border_1()
                        .border_color(t::BORDER)
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap_2()
                                .child(text(div(), center_label, t::TEXT_DIM))
                                .child(
                                    div()
                                        .text_xl()
                                        .text_color(t::TEXT)
                                        .font_weight(FontWeight(600.0))
                                        .child("▣"),
                                )
                                .child(text(
                                    div().font_weight(FontWeight(600.0)),
                                    state_line.clone(),
                                    state_color,
                                )),
                        )
                        .child(
                            // Safe-area corner marks
                            div()
                                .absolute()
                                .inset(px(24.))
                                .border_t_1()
                                .border_l_1()
                                .border_color(t::BORDER)
                                .opacity(0.6),
                        )
                        .child(
                            // State chip, top-right
                            div()
                                .absolute()
                                .top_1()
                                .right_1()
                                .rounded_md()
                                .bg(t::BG_ROW)
                                .border_1()
                                .border_color(t::BORDER)
                                .px_1p5()
                                .text_xs()
                                .text_color(state_color)
                                .child(state_line),
                        ),
                ),
        )
    }

    // ---- context bar ------------------------------------------------------

    fn context_bar(&mut self, cx: &mut Context<Self>) -> Div {
        let s = &self.state;

        let stream = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
            root.state.toggle_streaming();
            cx.notify();
        });
        let record = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
            root.state.toggle_recording();
            cx.notify();
        });
        let replay = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
            root.state.arm_replay_buffer();
            cx.notify();
        });
        let save = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
            root.state.save_replay_buffer();
            cx.notify();
        });
        let stop = cx.listener(move |root, _e: &ClickEvent, _w, cx| {
            root.state.stop_all();
            cx.notify();
        });

        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_x_2()
            .px_2()
            .py_1()
            .bg(t::BG_PANEL)
            .border_t_1()
            .border_color(t::BORDER)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_x_2()
                    .child(bar_button(
                        "btn-stream",
                        if s.streaming {
                            "Stop Streaming"
                        } else {
                            "Start Streaming"
                        },
                        t::ACCENT,
                        s.streaming,
                        stream,
                    ))
                    .child(bar_button(
                        "btn-record",
                        if s.recording {
                            "Stop Recording"
                        } else {
                            "Start Recording"
                        },
                        t::AMBER,
                        s.recording,
                        record,
                    ))
                    .child(bar_button(
                        "btn-replay",
                        if s.replay_armed {
                            "Replay Armed"
                        } else {
                            "Replay Buffer"
                        },
                        t::METER,
                        s.replay_armed,
                        replay,
                    ))
                    .child(bar_button(
                        "btn-save",
                        "Save Replay",
                        t::METER_HOT,
                        false,
                        save,
                    ))
                    .child(bar_button("btn-stop", "Stop All", t::DANGER, false, stop)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_x_2()
                    .child(text(div(), "Stream:", t::TEXT_DIM))
                    .child(text(div(), "RustObs Live", t::ACCENT))
                    .child(if s.streaming || s.recording {
                        text(
                            div(),
                            format!(
                                "{}/{}",
                                AppState::fmt_secs(s.stream_secs()),
                                AppState::fmt_secs(s.record_secs())
                            ),
                            t::TEXT,
                        )
                    } else {
                        text(div(), "00:00 / 00:00", t::TEXT_DIM)
                    }),
            )
    }

    // ---- status bar --------------------------------------------------------

    fn status_bar(&self) -> Div {
        let s = &self.state;
        div()
            .flex()
            .items_center()
            .justify_between()
            .px_2()
            .py_0p5()
            .bg(t::BG_STATUS)
            .border_t_1()
            .border_color(t::BORDER)
            .text_xs()
            .child(
                div()
                    .flex()
                    .gap_x_3()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_x_1()
                            .child(div().w(px(6.)).h(px(6.)).rounded_full().bg(
                                if s.streaming || s.recording {
                                    t::ACCENT
                                } else {
                                    t::BG_TRACK
                                },
                            ))
                            .child(text(div(), s.status_line(), t::TEXT)),
                    )
                    .child(text(
                        div(),
                        format!("CPU {}%", s.cpu_percent()),
                        t::TEXT_DIM,
                    ))
                    .child(text(
                        div(),
                        format!("Bitrate {:.1} Mbps", s.bitrate_mbps()),
                        t::TEXT_DIM,
                    ))
                    .child(text(div(), "1280×720 · 60 fps", t::TEXT_DIM)),
            )
            .child(text(
                div(),
                format!(
                    "RustObs 0.1.0 · profile {} · Mint Night card",
                    PROFILES.get(s.profile_index).unwrap_or(&"Default")
                ),
                t::TEXT_DIM,
            ))
    }
}

// ===========================================================================
// Shared widgets
// ===========================================================================

/// Colored inline text: `base` is a (possibly pre-styled) div, the text is
/// added as its child. Plain `String`/`&str` children can't take
/// `.text_color` directly, so color is applied on the wrapping div.
fn text(base: Div, content: impl Into<SharedString>, color: Hsla) -> Div {
    base.text_color(color).child(content.into())
}

/// A small square toggle used in the mixer (M / S / volume step).
/// The element id (a stable string) is required: `on_click` lives on the
/// stateful wrapper produced by `.id(...)`, not on a bare `Div`.
fn pill(
    id: impl Into<ElementId>,
    label: &str,
    active: bool,
    active_color: Hsla,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .w_4()
        .h_4()
        .rounded_md()
        .cursor_pointer()
        .text_xs()
        .flex()
        .justify_center()
        .items_center()
        .bg(if active { active_color } else { t::BG_TRACK })
        .border_1()
        .border_color(if active { active_color } else { t::BORDER })
        .text_color(if active { t::ACCENT_TEXT } else { t::TEXT_DIM })
        .child(label.to_string())
        .id(id)
        .on_click(on_click)
        .into_any_element()
}

/// Volume step button (− is neutral, + is accent-colored).
fn pill_volume(
    id: impl Into<ElementId>,
    label: &str,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let is_up = label == "+";
    div()
        .w_4()
        .h_4()
        .rounded_md()
        .cursor_pointer()
        .text_xs()
        .flex()
        .justify_center()
        .items_center()
        .bg(if is_up { t::ACCENT } else { t::BG_TRACK })
        .border_1()
        .border_color(if is_up { t::ACCENT } else { t::BORDER })
        .text_color(if is_up { t::ACCENT_TEXT } else { t::TEXT_DIM })
        .child(label.to_string())
        .id(id)
        .on_click(on_click)
        .into_any_element()
}

/// A transport-bar button (OBS's context-bar style).
fn bar_button(
    id: impl Into<ElementId>,
    label: &str,
    color: Hsla,
    active: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    div()
        .px_3()
        .py_1()
        .rounded_lg()
        .cursor_pointer()
        .font_weight(FontWeight(600.0))
        .text_sm()
        .flex()
        .items_center()
        .gap_x_1()
        .bg(if active { color } else { t::BG_ROW })
        .border_1()
        .border_color(if active { color } else { t::BORDER })
        .text_color(if active { t::ACCENT_TEXT } else { t::TEXT_DIM })
        .child(div().w(px(6.)).h(px(6.)).rounded_full().bg(if active {
            t::ACCENT_TEXT
        } else {
            t::BG_TRACK
        }))
        .child(label.to_string())
        .id(id)
        .on_click(on_click)
        .into_any_element()
}
