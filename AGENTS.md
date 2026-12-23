# RustObs — project rules

## Build & dependency constraints (non-negotiable)
- `gpui = "0.3.0"` and `gpui_platform = "0.3.0"` (crates.io). Never bump to 0.4-dev without a full API audit.
- Edition 2024. Rust 1.100.1 on Windows (MSVC, x86_64), D3D11 renderer.
- Pure model in `state.rs`: **no `gpui` imports**. Model must be unit-testable without a window.
- Palette lives only in `theme.rs`. Every color used by `app.rs` comes from `t::*`.
- `App::spawn` closures take exactly one `&mut AsyncApp` arg. `Context::update_app` does not exist in 0.3.0 — do not use it.
- `font_weight` takes `FontWeight(f32)`, never a bare `f32`.
- `on_click` lives on the stateful wrapper produced by `.id(...)` — every clickable element must call `.id(<stable string>)` before `.on_click(...)`.
- Click events bubble in 0.3.0 (no stop-bubbling): remove buttons and selectable names must be **siblings**, never nested inside each other.
- Every `cx.listener` closure that mutates view state must end with `cx.notify()`.
- `Entity::update` returns `R`, not `Result` — use `cx.with_window(entity_id, ...)` for guards that can be `None` when the window closed.
- Plain `String`/`&str` are `IntoElement` but NOT `Styled` — wrap colored text in a parent div.

## Code quality constraints
- `cargo build` must compile with **zero warnings** and **zero errors**.
- `cargo fmt --check` must pass (nightly-unstable features avoided; stable rustfmt only).
- `cargo clippy --all-targets` must pass with **zero warnings** (including `dead_code`).
- `cargo test` must pass: every test green.
- End-to-end: `cargo run` must launch a window and stay alive until `cx.quit()` or window close.

## Test requirements
- Unit tests live in `#[cfg(test)] mod tests` at the bottom of `state.rs`.
- Cover: scene add/remove/select, source add/remove/select, streaming/record/replay toggle/stop, tick timers, meter levels, profile selection, `fmt_secs`, `status_line`.
- No test may require a GPU/window — model tests run headless.

## The loop
1. Edit code.
2. `cargo fmt` → `cargo clippy --all-targets` → `cargo test` → `cargo build`.
3. If any step fails, fix and repeat from step 1.
4. Only when all pass is the change considered done.
