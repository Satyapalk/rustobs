# RustObs

An OBS-style capture/streaming studio UI built with **Rust + GPUI 0.3.0** under `D:\satya project\rustobs\rustobs\`.

## Layout

Mirrors OBS Basic's main window:

| Panel | Contents |
|-------|----------|
| Menu bar | File / Edit / Profile / View / Help |
| Scenes | Scene list with add/remove/select |
| Sources | Source list for the active scene (add/remove/select) |
| Audio mixer | Meters, mute/solo toggles, volume steps per source |
| Preview | Canvas (16:9) with state chip, timer, safe-area corners |
| Context bar | Stream / Record / Replay Buffer / Save Replay / Stop All |
| Status bar | Status line, CPU, bitrate, resolution, profile |

## Color card: "Mint Night"

Replaces OBS's default gray theme with a dark purple-night palette accented in mint green:

- `BG_WINDOW` / `BG_PANEL` — deep night backgrounds
- `ACCENT` — mint (buttons, selection, focus rings)
- `METER` / `METER_HOT` — meter bar fills
- `AMBER` — recording accent
- `DANGER` — delete/stop actions

The full palette lives in `src/theme.rs`.

## Build

```sh
cd D:\satya project\rustobs\rustobs
cargo build
cargo run
```

- GPUI pinned to `0.3.0` + `gpui_platform` `0.3.0` (crates.io)
- Edition 2024, Rust 1.100.1 on Windows (MSVC, x86_64)
- D3D11 renderer (via `gpui_renderer_d3d11`)

## Credits

UI layout and functions are based on [**obs-studio**](https://github.com/obsproject/obs-studio) — the open-source OBS Broadcaster software used for video recording and live streaming. Scenes, sources, preview, mixer, stream/record/replay controls, and status bar follow OBS's established workflow.
