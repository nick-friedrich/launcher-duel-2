mod launcher;

use launcher::{Launcher, MARGIN, view};
use launcher_core::{MAX_HEIGHT, Model, WIDTH};
use rune::{
    Align, App, AppSpec, DisplayTarget, OverlayPlacement, RunOptions, ScreenEdge, WindowOptions,
    WindowSpec,
};

/// As tall as the panel gets, plus room for its shadow. The panel animates inside.
const SIZE: (f32, f32) = (WIDTH + 2.0 * MARGIN, MAX_HEIGHT + 2.0 * MARGIN);
const SHORTCUT: &str = "ctrl+alt+r";

fn main() {
    let show_now = std::env::args().any(|a| a == "--show");
    rune::run_windows_with(RunOptions { accessory: true }, move |_| {
        let spec = AppSpec::<Launcher> {
            setup: Some(|s, waker| s.load_icons(waker)),
            ..AppSpec::new("Launcher", SIZE, || unreachable!(), view)
        };
        let app = App::new(spec).windowless();
        let me = app.handle();
        me.place(
            DisplayTarget::UnderPointer,
            OverlayPlacement::Edge {
                edge: ScreenEdge::Top,
                margin: 190.0 - MARGIN,
                align: Align::Center,
                inset: 0.0,
            },
        );
        if show_now {
            me.open();
        }
        let app = app
            .init(move || Launcher::new(Model::load(), me))
            .global_shortcut(SHORTCUT, |s, _| s.toggle())
            .on_focus(|s, focused, _| {
                if !focused {
                    s.hide()
                }
            });
        // The panel draws its own shadow; the system one would outline the whole window.
        let options = WindowOptions::launcher_panel().macos(|m| m.shadow(false));
        vec![WindowSpec::from_app("launcher", app).options(options)]
    });
}
