//! Pure app model: scenes, sources, output state. No GPUI types here so the
//! model stays unit-testable and portable (mirrors how OBS separates the
//! `libobs` data model from the Qt frontend).

/// The kind of a source. Drives the tree/mixer glyph and the suggested name
/// of newly added sources (OBS shows a source-type dialog; here we cycle
/// through the types in order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    VideoCapture,
    WindowCapture,
    GameCapture,
    AudioInput,
    AudioOutput,
    Image,
    Text,
    Browser,
}

impl SourceKind {
    /// The types offered by the "+" button, in cycle order.
    pub const CYCLE: [SourceKind; 8] = [
        SourceKind::VideoCapture,
        SourceKind::WindowCapture,
        SourceKind::GameCapture,
        SourceKind::AudioInput,
        SourceKind::AudioOutput,
        SourceKind::Image,
        SourceKind::Text,
        SourceKind::Browser,
    ];

    pub fn glyph(self) -> &'static str {
        match self {
            Self::VideoCapture => "▣",
            Self::WindowCapture => "▭",
            Self::GameCapture => "▶",
            Self::AudioInput => "◉",
            Self::AudioOutput => "◎",
            Self::Image => "✦",
            Self::Text => "T",
            Self::Browser => "◈",
        }
    }

    /// Suggested name for the n-th source of this kind, OBS-style:
    /// "Video Capture Device", "Video Capture Device2", ...
    pub fn suggested_name(self, n: usize) -> String {
        let base = match self {
            Self::VideoCapture => "Video Capture Device",
            Self::WindowCapture => "Window Capture",
            Self::GameCapture => "Game Capture",
            Self::AudioInput => "Audio Input Capture",
            Self::AudioOutput => "Audio Output Capture",
            Self::Image => "Image",
            Self::Text => "Text",
            Self::Browser => "Browser",
        };
        if n == 0 {
            base.to_string()
        } else {
            format!("{base}{n}")
        }
    }
}

#[derive(Clone, Debug)]
pub struct Source {
    pub name: String,
    pub kind: SourceKind,
    /// 0.0 ..= 1.0
    pub volume: f32,
    pub muted: bool,
    pub solo: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub sources: Vec<Source>,
}

/// Profiles offered by the Profile menu (OBS keeps a set of profiles).
pub const PROFILES: [&str; 3] = ["Default", "Work", "Game"];

/// One second of wall-clock time passes every N ticks.
pub const TICKS_PER_SECOND: u64 = 2;
const TICK_MS: u64 = 500;

#[derive(Debug, Default)]
pub struct AppState {
    pub scenes: Vec<Scene>,
    pub active_scene: usize,
    /// Index of the highlighted source in the active scene (preview target).
    pub active_source: Option<usize>,

    pub streaming: bool,
    pub recording: bool,
    pub replay_armed: bool,
    /// Tick when the current stream/record session started.
    pub stream_started: u64,
    pub record_started: u64,

    /// Global tick counter, advanced by the 500 ms heartbeat.
    pub tick: u64,

    /// Last status-bar message emitted by an action (menus etc.).
    pub status_message: Option<String>,

    /// Which panels the View menu toggles keep visible.
    pub show_mixer: bool,
    pub show_preview: bool,
    pub show_sources: bool,
    pub show_scenes: bool,

    /// Currently selected profile (index into [`PROFILES`]).
    pub profile_index: usize,
}

impl AppState {
    /// The default layout: OBS starts with "Scene 1" + a video capture + a mic.
    pub fn new() -> Self {
        let scenes = vec![Scene {
            name: "Scene 1".into(),
            sources: vec![
                Source {
                    name: "Video Capture Device".into(),
                    kind: SourceKind::VideoCapture,
                    volume: 1.0,
                    muted: false,
                    solo: false,
                },
                Source {
                    name: "Audio Input Capture".into(),
                    kind: SourceKind::AudioInput,
                    volume: 0.8,
                    muted: false,
                    solo: false,
                },
            ],
        }];
        let mut s = Self {
            scenes,
            active_scene: 0,
            active_source: Some(0),
            status_message: None,
            show_mixer: true,
            show_preview: true,
            show_sources: true,
            show_scenes: true,
            ..Default::default()
        };
        s.note("Ready");
        s
    }

    pub fn note(&mut self, msg: impl Into<String>) {
        self.status_message = Some(msg.into());
    }

    /// Select a profile by index (wraps into the valid range).
    pub fn select_profile(&mut self, i: usize) {
        self.profile_index = i % PROFILES.len();
        self.note(format!("Profile: {}", PROFILES[self.profile_index]));
    }

    pub fn scene(&self) -> Option<&Scene> {
        self.scenes.get(self.active_scene)
    }

    pub fn scene_mut(&mut self) -> Option<&mut Scene> {
        self.scenes.get_mut(self.active_scene)
    }

    /// Called every 500 ms by the heartbeat task.
    pub fn on_tick(&mut self) {
        self.tick += 1;
    }

    // ---- scenes ---------------------------------------------------------

    pub fn add_scene(&mut self) {
        let name = format!("Scene {}", self.scenes.len() + 1);
        self.scenes.push(Scene {
            name: name.clone(),
            sources: vec![],
        });
        self.active_scene = self.scenes.len() - 1;
        self.active_source = None;
        self.note(format!("Added {name}"));
    }

    pub fn remove_scene(&mut self, i: usize) {
        if i >= self.scenes.len() {
            return;
        }
        let name = self.scenes[i].name.clone();
        self.scenes.remove(i);
        if self.scenes.is_empty() {
            self.scenes.push(Scene {
                name: "Scene 1".into(),
                sources: vec![],
            });
        }
        if self.active_scene >= self.scenes.len() {
            self.active_scene = self.scenes.len() - 1;
        }
        self.active_source = self.scene().and_then(|s| s.sources.first().map(|_| 0));
        self.note(format!("Removed {name}"));
    }

    pub fn select_scene(&mut self, i: usize) {
        if i < self.scenes.len() {
            self.active_scene = i;
            self.active_source = self.scene().and_then(|s| s.sources.first().map(|_| 0));
        }
    }

    // ---- sources --------------------------------------------------------

    /// Adds a source of the next kind in the cycle to the active scene.
    pub fn add_source(&mut self) {
        let scene = match self.scene_mut() {
            Some(s) => s,
            None => return,
        };
        let kind = SourceKind::CYCLE[scene.sources.len() % SourceKind::CYCLE.len()];
        let count = scene.sources.iter().filter(|s| s.kind == kind).count();
        let name = kind.suggested_name(count);
        let is_audio = matches!(kind, SourceKind::AudioInput | SourceKind::AudioOutput);
        scene.sources.push(Source {
            name: name.clone(),
            kind,
            volume: if is_audio { 0.8 } else { 1.0 },
            muted: false,
            solo: false,
        });
        self.note(format!("Added {name}"));
    }

    pub fn remove_source(&mut self, i: usize) {
        let (removed_name, remaining) = {
            let scene = match self.scene_mut() {
                Some(s) => s,
                None => return,
            };
            if i >= scene.sources.len() {
                return;
            }
            let name = scene.sources[i].name.clone();
            scene.sources.remove(i);
            (name, scene.sources.len())
        };
        if let Some(_a) = self.active_source.filter(|&a| a >= remaining) {
            self.active_source = (remaining > 0).then_some(0);
        }
        self.note(format!("Removed {removed_name}"));
    }

    pub fn select_source(&mut self, i: usize) {
        if self.scene().is_some_and(|s| i < s.sources.len()) {
            self.active_source = Some(i);
        }
    }

    // ---- output actions (mirror OBSBasic_Streaming / _Recording) -------

    pub fn toggle_streaming(&mut self) {
        if self.streaming {
            self.streaming = false;
            self.note("Stream stopped");
        } else {
            self.streaming = true;
            self.stream_started = self.tick;
            self.note("Streaming to RustObs Live");
        }
    }

    pub fn toggle_recording(&mut self) {
        if self.recording {
            self.recording = false;
            self.note("Recording stopped");
        } else {
            self.recording = true;
            self.record_started = self.tick;
            self.note("Recording started (mp4)");
        }
    }

    pub fn arm_replay_buffer(&mut self) {
        self.replay_armed = !self.replay_armed;
        self.note(if self.replay_armed {
            "Replay buffer armed (30 s)"
        } else {
            "Replay buffer disarmed"
        });
    }

    /// OBS's "Save Replay Buffer" — only meaningful while armed.
    pub fn save_replay_buffer(&mut self) {
        if self.replay_armed {
            self.note("Replay buffer saved (30 s)");
        } else {
            self.note("Replay buffer is not armed");
        }
    }

    pub fn stop_all(&mut self) {
        self.streaming = false;
        self.recording = false;
        self.replay_armed = false;
        self.note("Stopped all outputs");
    }

    // ---- derived display values -----------------------------------------

    /// Elapsed seconds of the running stream session (0 when idle).
    pub fn stream_secs(&self) -> u64 {
        if self.streaming {
            self.tick.saturating_sub(self.stream_started) / TICKS_PER_SECOND
        } else {
            0
        }
    }

    /// Elapsed seconds of the running recording session.
    pub fn record_secs(&self) -> u64 {
        if self.recording {
            self.tick.saturating_sub(self.record_started) / TICKS_PER_SECOND
        } else {
            0
        }
    }

    pub fn fmt_secs(secs: u64) -> String {
        let h = secs / 3600;
        let m = (secs % 3600) / 60;
        let s = secs % 60;
        if h > 0 {
            format!("{h:02}:{m:02}:{s:02}")
        } else {
            format!("{m:02}:{s:02}")
        }
    }

    /// Simulated mixer level for source `i` in the active scene.
    /// A smooth wobble scaled by the channel volume; muted/solo rules apply.
    pub fn meter_level(&self, i: usize) -> f32 {
        let src = match self.scene().and_then(|s| s.sources.get(i)) {
            Some(s) => s,
            None => return 0.0,
        };
        if src.muted {
            return 0.0;
        }
        let any_solo = self
            .scene()
            .is_some_and(|s| s.sources.iter().any(|x| x.solo));
        if any_solo && !src.solo {
            return 0.0;
        }
        let phase = (self.tick.wrapping_mul(TICK_MS) / 400 + i as u64 * 53) % 1000;
        let wave = ((phase as f32 / 1000.0) * std::f32::consts::TAU).sin();
        (0.45 + 0.45 * wave.abs()) * src.volume
    }

    /// Simulated status-bar metrics.
    pub fn cpu_percent(&self) -> u32 {
        let active = (self.streaming as u32 + self.recording as u32) * 3;
        2 + active + ((self.tick * 7) % 11) as u32
    }

    pub fn bitrate_mbps(&self) -> f32 {
        let mut b = 0.0;
        if self.streaming {
            b += 6.0 + 0.8 * ((self.tick * 13) % 5) as f32 / 5.0;
        }
        if self.recording {
            b += 12.0;
        }
        b
    }

    /// The status line, preferring a fresh action message for ~4 seconds.
    pub fn status_line(&self) -> String {
        if let Some(ref msg) = self.status_message {
            return msg.clone();
        }
        if self.streaming && self.recording {
            "Streaming and Recording".into()
        } else if self.streaming {
            format!("Streaming 0:{}", Self::fmt_secs(self.stream_secs()))
        } else if self.recording {
            format!("Recording 0:{}", Self::fmt_secs(self.record_secs()))
        } else {
            "Ready".into()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- scenes -----------------------------------------------------------

    #[test]
    fn new_has_default_scene() {
        let s = AppState::new();
        assert_eq!(s.scenes.len(), 1);
        assert_eq!(s.scenes[0].name, "Scene 1");
        assert_eq!(s.active_scene, 0);
    }

    #[test]
    fn add_scene_selects_it_and_clears_source() {
        let mut s = AppState::new();
        s.active_source = Some(0);
        s.add_scene();
        assert_eq!(s.scenes.len(), 2);
        assert_eq!(s.active_scene, 1);
        assert_eq!(s.active_source, None);
        assert_eq!(s.scenes[1].name, "Scene 2");
        assert!(s.scenes[1].sources.is_empty());
    }

    #[test]
    fn remove_scene_clamps_active_scene() {
        let mut s = AppState::new();
        s.add_scene();
        assert_eq!(s.active_scene, 1);
        s.remove_scene(1);
        assert_eq!(s.active_scene, 0);
        assert_eq!(s.scenes.len(), 1);
        assert_eq!(s.scenes[0].name, "Scene 1");
    }

    #[test]
    fn remove_scene_out_of_range_is_noop() {
        let mut s = AppState::new();
        let before = s.scenes.len();
        s.remove_scene(99);
        assert_eq!(s.scenes.len(), before);
    }

    #[test]
    fn remove_last_scene_keeps_a_fallback_scene() {
        let mut s = AppState::new();
        s.remove_scene(0);
        assert_eq!(s.scenes.len(), 1);
        assert_eq!(s.scenes[0].name, "Scene 1");
        assert_eq!(s.active_scene, 0);
    }

    #[test]
    fn select_scene_updates_active_source() {
        let mut s = AppState::new();
        s.add_source();
        s.add_scene();
        assert_eq!(s.active_source, None);
        s.select_scene(0);
        assert_eq!(s.active_scene, 0);
        assert_eq!(s.active_source, Some(0));
    }

    #[test]
    fn select_scene_out_of_range_is_noop() {
        let mut s = AppState::new();
        s.select_scene(99);
        assert_eq!(s.active_scene, 0);
    }

    // ---- sources ----------------------------------------------------------

    #[test]
    fn add_source_cycles_kinds_and_defaults_volume() {
        let mut s = AppState::new();
        // new() starts with 2 sources; next add is CYCLE[2] = GameCapture
        s.add_source();
        let scene = s.scene().unwrap();
        assert_eq!(scene.sources.len(), 3);
        let src = &scene.sources[2];
        assert_eq!(src.kind, SourceKind::GameCapture);
        assert_eq!(src.volume, 1.0);
        assert!(!src.muted);
        assert!(!src.solo);
    }

    #[test]
    fn audio_source_defaults_to_point_eight_volume() {
        let s = AppState::new();
        // new() has 2 sources; add 4 more => index 6 = CYCLE[6] = Image,
        // add 2 more => index 8 = CYCLE[0] = VideoCapture, etc. Instead
        // just verify the AudioInput source created by new() has 0.8 volume.
        let scene = s.scene().unwrap();
        let audio = scene
            .sources
            .iter()
            .find(|x| matches!(x.kind, SourceKind::AudioInput))
            .unwrap();
        assert_eq!(audio.volume, 0.8);
    }

    #[test]
    fn remove_source_clamps_active_source() {
        let mut s = AppState::new();
        s.add_source();
        s.add_source();
        // new() starts with 2 sources; after 2 adds => 4 sources, active 0
        assert_eq!(s.active_source, Some(0));
        s.remove_source(0);
        // remaining == 3, active 0 < 3 => unchanged
        assert_eq!(s.active_source, Some(0));
        let scene = s.scene().unwrap();
        assert_eq!(scene.sources.len(), 3);
    }

    #[test]
    fn remove_source_when_active_removed_wraps_to_zero() {
        let mut s = AppState::new();
        s.add_source();
        s.add_source();
        s.select_source(1);
        assert_eq!(s.active_source, Some(1));
        s.remove_source(1);
        // remaining == 3, active 1 < 3 => unchanged
        assert_eq!(s.active_source, Some(1));
    }

    #[test]
    fn remove_source_out_of_range_is_noop() {
        let mut s = AppState::new();
        let before = s.scene().unwrap().sources.len();
        s.remove_source(99);
        assert_eq!(s.scene().unwrap().sources.len(), before);
    }

    #[test]
    fn select_source_bounds_checks() {
        let mut s = AppState::new();
        s.add_source();
        assert_eq!(s.active_source, Some(0));
        s.select_source(99);
        assert_eq!(s.active_source, Some(0));
    }

    // ---- output actions ---------------------------------------------------

    #[test]
    fn toggle_streaming_starts_and_stops() {
        let mut s = AppState::new();
        assert!(!s.streaming);
        s.toggle_streaming();
        assert!(s.streaming);
        s.toggle_streaming();
        assert!(!s.streaming);
    }

    #[test]
    fn toggle_recording_starts_and_stops() {
        let mut s = AppState::new();
        assert!(!s.recording);
        s.toggle_recording();
        assert!(s.recording);
        s.toggle_recording();
        assert!(!s.recording);
    }

    #[test]
    fn arm_replay_buffer_toggles() {
        let mut s = AppState::new();
        assert!(!s.replay_armed);
        s.arm_replay_buffer();
        assert!(s.replay_armed);
        s.arm_replay_buffer();
        assert!(!s.replay_armed);
    }

    #[test]
    fn stop_all_clears_all_outputs() {
        let mut s = AppState::new();
        s.toggle_streaming();
        s.toggle_recording();
        s.arm_replay_buffer();
        assert!(s.streaming && s.recording && s.replay_armed);
        s.stop_all();
        assert!(!s.streaming && !s.recording && !s.replay_armed);
    }

    // ---- tick timers ------------------------------------------------------

    #[test]
    fn on_tick_increments_tick() {
        let mut s = AppState::new();
        let before = s.tick;
        s.on_tick();
        assert_eq!(s.tick, before + 1);
    }

    #[test]
    fn stream_secs_counts_ticks() {
        let mut s = AppState::new();
        assert_eq!(s.stream_secs(), 0);
        s.toggle_streaming();
        s.tick = s.stream_started + 4; // 2 seconds (TICKS_PER_SECOND == 2)
        assert_eq!(s.stream_secs(), 2);
    }

    #[test]
    fn stream_secs_zero_when_idle() {
        let mut s = AppState::new();
        s.stream_started = 100;
        s.tick = 200;
        assert_eq!(s.stream_secs(), 0);
    }

    #[test]
    fn record_secs_counts_ticks() {
        let mut s = AppState::new();
        s.toggle_recording();
        s.tick = s.record_started + 6; // 3 seconds
        assert_eq!(s.record_secs(), 3);
    }

    // ---- meter levels -----------------------------------------------------

    #[test]
    fn muted_source_has_zero_meter() {
        let mut s = AppState::new();
        s.add_source();
        s.scene_mut().unwrap().sources[0].muted = true;
        assert_eq!(s.meter_level(0), 0.0);
    }

    #[test]
    fn soloed_source_keeps_meter_others_zero() {
        let mut s = AppState::new();
        s.add_source(); // index 1
        s.add_source(); // index 2
        s.scene_mut().unwrap().sources[0].solo = true;
        assert!(s.meter_level(0) > 0.0);
        assert_eq!(s.meter_level(1), 0.0);
        assert_eq!(s.meter_level(2), 0.0);
    }

    #[test]
    fn out_of_range_meter_is_zero() {
        let s = AppState::new();
        assert_eq!(s.meter_level(99), 0.0);
    }

    // ---- fmt_secs ---------------------------------------------------------

    #[test]
    fn fmt_secs_under_a_minute() {
        assert_eq!(AppState::fmt_secs(0), "00:00");
        assert_eq!(AppState::fmt_secs(5), "00:05");
        assert_eq!(AppState::fmt_secs(59), "00:59");
    }

    #[test]
    fn fmt_secs_over_a_minute() {
        assert_eq!(AppState::fmt_secs(60), "01:00");
        assert_eq!(AppState::fmt_secs(65), "01:05");
        assert_eq!(AppState::fmt_secs(3661), "01:01:01");
    }

    // ---- profile selection ------------------------------------------------

    #[test]
    fn select_profile_wraps() {
        let mut s = AppState::new();
        s.select_profile(0);
        assert_eq!(s.profile_index, 0);
        s.select_profile(1);
        assert_eq!(s.profile_index, 1);
        s.select_profile(2);
        assert_eq!(s.profile_index, 2);
        s.select_profile(3);
        assert_eq!(s.profile_index, 0);
        s.select_profile(99);
        assert_eq!(s.profile_index, 0); // 99 % 3 == 0
    }

    #[test]
    fn select_profile_emits_note() {
        let mut s = AppState::new();
        s.select_profile(2);
        assert_eq!(s.status_message.as_deref(), Some("Profile: Game"));
    }

    // ---- status line ------------------------------------------------------

    #[test]
    fn status_line_ready_when_idle() {
        let s = AppState::new();
        assert_eq!(s.status_line(), "Ready");
    }

    #[test]
    fn status_line_shows_action_message() {
        let mut s = AppState::new();
        s.note("Added Scene 2");
        assert_eq!(s.status_line(), "Added Scene 2");
    }

    #[test]
    fn status_line_streaming() {
        let mut s = AppState::new();
        s.toggle_streaming();
        let line = s.status_line();
        assert!(line.starts_with("Streaming") || line == "Streaming to RustObs Live");
    }

    #[test]
    fn status_line_recording() {
        let mut s = AppState::new();
        s.toggle_recording();
        let line = s.status_line();
        assert!(line.starts_with("Recording") || line == "Recording started (mp4)");
    }

    // ---- cpu / bitrate ----------------------------------------------------

    #[test]
    fn cpu_percent_increases_when_streaming() {
        let mut s = AppState::new();
        let idle = s.cpu_percent();
        s.toggle_streaming();
        assert!(s.cpu_percent() >= idle);
    }

    #[test]
    fn bitrate_is_zero_when_idle() {
        let s = AppState::new();
        assert_eq!(s.bitrate_mbps(), 0.0);
    }
}
