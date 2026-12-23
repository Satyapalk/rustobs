mod app;
mod state;
mod theme;

use std::time::Duration;

use gpui::{App, AsyncApp, Bounds, WindowBounds, WindowOptions, prelude::*, px, size};
use gpui_platform::application;

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1400.), px(860.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| {
                let root = cx.new(|_cx| app::Root::new());
                let root_entity = root.clone();
                let root_id = root.entity_id();

                // Global 500 ms heartbeat: stream/record timers + mixer meters.
                // `App::spawn` hands the task a &mut AsyncApp; we tick the
                // shared state through the Root entity. The `with_window`
                // guard keeps the loop running only while the window (and
                // therefore the Root entity) still exists, so closing the
                // window never panics on a dropped entity.
                cx.spawn(async move |cx: &mut AsyncApp| {
                    loop {
                        cx.background_executor()
                            .timer(Duration::from_millis(500))
                            .await;

                        let ticked = cx.with_window(root_id, |_window, app| {
                            root_entity.update(app, |root, cx| {
                                root.state.on_tick();
                                cx.notify();
                            });
                            true
                        });
                        if ticked.is_none() {
                            break;
                        }
                    }
                })
                .detach();

                root
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
