mod launcher;
mod panel;

use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::HotKey};
use gpui::{prelude::*, *};
use gpui_component::{Root, Theme, ThemeMode};
use gpui_kit_assets::AllAssets;
use launcher::Launcher;
use launcher_core::{Model, WIDTH};

const SHORTCUT: &str = "ctrl+alt+KeyG";

fn main() {
    let model = Model::load();
    let show_now = std::env::args().any(|a| a == "--show");
    gpui_platform::application()
        .with_assets(AllAssets)
        .run(move |cx| {
            cx.set_activation_policy(ActivationPolicy::Accessory);
            gpui_component::init(cx);
            Theme::change(ThemeMode::Dark, None, cx);

            let opening = cx.open_window(options(model.height(), cx), |window, cx| {
                let launcher = cx.new(|cx| Launcher::new(model, window, cx));
                cx.new(|cx| Root::new(launcher, window, cx).bg(transparent_black()))
            });

            let hotkeys = GlobalHotKeyManager::new().expect("hotkey manager");
            let shortcut: HotKey = SHORTCUT.parse().expect("valid shortcut");
            hotkeys.register(shortcut).expect("register the shortcut");
            let (sender, receiver) = async_channel::unbounded();
            GlobalHotKeyEvent::set_event_handler(Some(move |event: GlobalHotKeyEvent| {
                if event.state() == HotKeyState::Pressed {
                    sender.try_send(()).ok();
                }
            }));
            cx.spawn(async move |cx| {
                let _keep_registered = hotkeys;
                let mut view = None;
                let window = opening.await.expect("open the launcher panel");
                window
                    .update(cx, |root, _, _| {
                        view = root.view().clone().downcast::<Launcher>().ok()
                    })
                    .expect("the launcher window is open");
                let view = view.expect("the root holds the launcher");
                if show_now {
                    window
                        .update(cx, |_, w, cx| view.update(cx, |l, cx| l.show(w, cx)))
                        .ok();
                }
                while receiver.recv().await.is_ok() {
                    window
                        .update(cx, |_, w, cx| view.update(cx, |l, cx| l.toggle(w, cx)))
                        .ok();
                }
            })
            .detach();
        });
}

fn options(height: f32, cx: &App) -> WindowOptions {
    let size = size(px(WIDTH), px(height));
    // Changed for the second video: the display that is not the main one, if there is one.
    let main = cx.primary_display().map(|d| d.id());
    let display = cx.displays().iter().map(|d| d.id()).find(|id| Some(*id) != main).or(main);
    let mut bounds = Bounds::centered(display, size, cx);
    bounds.origin.y = px(190.);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        display_id: display,
        titlebar: None,
        focus: false,
        show: false,
        kind: WindowKind::PopUp,
        is_resizable: false,
        window_background: WindowBackgroundAppearance::Blurred,
        ..Default::default()
    }
}
