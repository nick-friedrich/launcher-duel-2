use std::sync::Arc;
use std::time::Instant;

use gpui::{prelude::*, *};
use gpui_component::input::{Input, InputEvent, InputState};
use launcher_core::*;

use crate::panel;

/// The same curve as Rune's `Spring::new(0.3, 0.0)`.
const RESIZE: SpringConfig = SpringConfig::new(438.65, 41.89, 1.0);

pub struct Launcher {
    field: Entity<InputState>,
    model: Model,
    icons: Vec<Arc<Image>>,
    /// By index into `model.clips`; `None` for text.
    clip_images: Vec<Option<Arc<Image>>>,
    emoji_scroll: UniformListScrollHandle,
    visible: bool,
    height: SpringState,
    last_frame: Option<Instant>,
}

impl Launcher {
    pub fn new(model: Model, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| InputState::new(window, cx).placeholder(model.mode.placeholder()));
        cx.subscribe_in(
            &field,
            window,
            |this, field, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    this.model.set_query(&field.read(cx).value());
                    this.reveal_picked();
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => {
                    let outcome = this.model.activate();
                    this.apply(outcome, window, cx);
                }
                _ => {}
            },
        )
        .detach();
        cx.observe_window_activation(window, |this, window, cx| {
            if this.visible && !window.is_window_active() {
                this.hide(window, cx);
            }
        })
        .detach();

        let icons = model
            .entries
            .iter()
            .map(|e| Arc::new(Image::from_bytes(ImageFormat::Png, e.icon_png.clone())))
            .collect();
        let height = SpringState {
            position: model.height(),
            velocity: 0.0,
        };
        let emoji_scroll = UniformListScrollHandle::new();
        Self {
            field,
            model,
            icons,
            clip_images: Vec::new(),
            emoji_scroll,
            visible: false,
            height,
            last_frame: None,
        }
    }

    pub fn toggle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.visible {
            self.hide(window, cx)
        } else {
            self.show(window, cx)
        }
    }

    pub fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.model.reset();
        self.clear_field(window, cx);
        self.field.update(cx, |field, cx| field.focus(window, cx));
        self.height = SpringState {
            position: self.model.height(),
            velocity: 0.0,
        };
        window.resize(size(px(WIDTH), px(self.height.position)));
        self.visible = true;
        window.activate_window();
    }

    fn hide(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.visible = false;
        if let Some(hide) = panel::hide(window) {
            cx.spawn(async move |_, _| hide()).detach();
        }
    }

    fn apply(&mut self, outcome: Outcome, window: &mut Window, cx: &mut Context<Self>) {
        match outcome {
            Outcome::Stay => {}
            Outcome::Switched => self.clear_field(window, cx),
            Outcome::Hide => self.hide(window, cx),
        }
    }

    fn clear_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.field.update(cx, |field, cx| {
            field.set_value("", window, cx);
            field.set_placeholder(self.model.mode.placeholder(), window, cx);
        });
        self.clip_images = self
            .model
            .clips
            .iter()
            .map(|clip| match clip {
                Clip::Image { png, .. } => {
                    Some(Arc::new(Image::from_bytes(ImageFormat::Png, png.to_vec())))
                }
                Clip::Text(_) => None,
            })
            .collect();
        self.reveal_picked();
        cx.notify();
    }

    fn reveal_picked(&self) {
        self.emoji_scroll
            .scroll_to_item(self.model.picked / EMOJI_COLUMNS, ScrollStrategy::Nearest);
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let (right, down) = match event.keystroke.key.as_str() {
            "down" => (0, 1),
            "up" => (0, -1),
            "right" => (1, 0),
            "left" => (-1, 0),
            "escape" => {
                let outcome = self.model.back();
                self.apply(outcome, window, cx);
                return cx.stop_propagation();
            }
            _ => return,
        };
        if self.model.step(right, down) {
            self.reveal_picked();
            cx.notify();
            cx.stop_propagation();
        }
    }

    /// GPUI blurs the whole window, so the window itself follows the spring.
    fn animate_height(&mut self, window: &mut Window) {
        let target = self.model.height();
        if RESIZE.is_settled(self.height, target, 0.25) {
            self.last_frame = None;
            if self.height.position != target {
                self.height = SpringState {
                    position: target,
                    velocity: 0.0,
                };
                window.resize(size(px(WIDTH), px(target)));
            }
            return;
        }
        let now = Instant::now();
        let elapsed = self
            .last_frame
            .replace(now)
            .map_or(1.0 / 120.0, |last| (now - last).as_secs_f32().min(0.05));
        self.height = RESIZE.step(self.height, target, elapsed);
        window.resize(size(px(WIDTH), px(self.height.position)));
        window.request_animation_frame();
    }

    fn click(
        position: usize,
        cx: &mut Context<Self>,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        cx.listener(move |this, _, window, cx| {
            this.model.picked = position;
            let outcome = this.model.activate();
            this.apply(outcome, window, cx);
        })
    }

    fn row(&self, position: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let glyph = |text: &'static str| {
            div()
                .size(px(32.))
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(22.))
                .child(text)
                .into_any_element()
        };
        let (icon, title, hint) = match &self.model.items[position] {
            Item::App(i) => (
                img(self.icons[*i].clone()).size(px(32.)).into_any_element(),
                self.model.entries[*i].name.clone(),
                "",
            ),
            Item::Command(Mode::Emoji) => (glyph("😀"), Mode::Emoji.title().into(), "Command"),
            Item::Command(mode) => (glyph("📋"), mode.title().into(), "Command"),
            Item::Answer(answer) => (glyph("🧮"), format!("= {answer}"), "Copy"),
            Item::Clip(i) => match &self.model.clips[*i] {
                clip @ Clip::Text(_) => (glyph("📄"), clip.title(), ""),
                clip @ Clip::Image { .. } => (glyph("🌄"), clip.title(), ""),
            },
            Item::Emoji(emoji) => (glyph(emoji), String::new(), ""),
        };
        div()
            .id(("row", position))
            .h(px(ROW_HEIGHT))
            .px_3()
            .flex()
            .items_center()
            .gap_3()
            .rounded(px(10.))
            .when(position == self.model.picked, |row| {
                row.bg(white().opacity(0.14))
            })
            .child(icon)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(15.))
                    .child(title),
            )
            .child(
                div()
                    .text_size(px(12.))
                    .text_color(white().opacity(0.45))
                    .child(hint),
            )
            .on_click(Self::click(position, cx))
    }

    fn preview(&self) -> Div {
        let pane = div()
            .flex_1()
            .h_full()
            .p_4()
            .overflow_hidden()
            .rounded(px(10.))
            .bg(black().opacity(0.2));
        match self.model.picked_clip() {
            Some(Clip::Text(text)) => pane
                .text_size(px(13.))
                .child(SharedString::from(text.clone())),
            Some(Clip::Image { .. }) => {
                let Item::Clip(i) = self.model.items[self.model.picked] else {
                    return pane;
                };
                let image = self.clip_images[i].clone();
                pane.children(image.map(|i| img(i).size_full().object_fit(ObjectFit::Contain)))
            }
            None => pane,
        }
    }

    fn emoji_row(&self, row: usize, cx: &mut Context<Self>) -> Div {
        let first = row * EMOJI_COLUMNS;
        let last = (first + EMOJI_COLUMNS).min(self.model.items.len());
        div()
            .w_full()
            .h(px(EMOJI_ROW_HEIGHT))
            .flex()
            .children((first..last).map(|position| {
                let Item::Emoji(emoji) = self.model.items[position] else {
                    return div().into_any_element();
                };
                div()
                    .id(("emoji", position))
                    .w(relative(1.0 / EMOJI_COLUMNS as f32))
                    .h_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(10.))
                    .text_size(px(32.))
                    .when(position == self.model.picked, |cell| {
                        cell.bg(white().opacity(0.14))
                    })
                    .child(emoji)
                    .on_click(Self::click(position, cx))
                    .into_any_element()
            }))
    }

    fn results(&self, cx: &mut Context<Self>) -> AnyElement {
        let rows = |cx: &mut Context<Self>| {
            (0..self.model.items.len())
                .map(|i| self.row(i, cx))
                .collect::<Vec<_>>()
        };
        match self.model.mode {
            Mode::Apps => div()
                .flex()
                .flex_col()
                .children(rows(cx))
                .into_any_element(),
            Mode::Clipboard => div()
                .size_full()
                .flex()
                .gap_2()
                .child(div().w(px(300.)).flex().flex_col().children(rows(cx)))
                .child(self.preview())
                .into_any_element(),
            Mode::Emoji => uniform_list(
                "emoji",
                self.model.emoji_rows(),
                cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                    range.map(|row| this.emoji_row(row, cx)).collect::<Vec<_>>()
                }),
            )
            .track_scroll(&self.emoji_scroll)
            .size_full()
            .into_any_element(),
        }
    }
}

impl Render for Launcher {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.animate_height(window);
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgba(0x1c1c2099))
            .text_color(white().opacity(0.92))
            .capture_key_down(cx.listener(Self::key))
            .child(
                div()
                    .h(px(FIELD_HEIGHT))
                    .flex_none()
                    .px_2()
                    .flex()
                    .items_center()
                    .child(Input::new(&self.field).appearance(false).text_size(px(20.))),
            )
            .child(
                div()
                    .h(px(1.))
                    .flex_none()
                    .w_full()
                    .bg(white().opacity(0.1)),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .p(px(PADDING))
                    .child(self.results(cx)),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::Launcher;
    use gpui::TestAppContext;
    use launcher_core::{Clipboard, Item, Mode, Model, installed};

    #[gpui::test]
    fn searches_calculates_and_switches_modes(cx: &mut TestAppContext) {
        cx.update(gpui_component::init);
        let model = Model::new(installed(), Clipboard::demo());
        let (launcher, cx) = cx.add_window_view(|window, cx| Launcher::new(model, window, cx));
        launcher.update_in(cx, |l, window, cx| l.show(window, cx));
        cx.run_until_parked();

        cx.simulate_input("6*7");
        launcher.read_with(cx, |l, _| {
            assert_eq!(l.model.items, [Item::Answer("42".into())])
        });

        launcher.update_in(cx, |l, window, cx| l.show(window, cx));
        cx.simulate_input("system set");
        launcher.read_with(cx, |l, _| {
            let Item::App(i) = l.model.items[0] else {
                panic!("expected an app")
            };
            assert_eq!(l.model.entries[i].name, "System Settings");
        });

        launcher.update_in(cx, |l, window, cx| l.show(window, cx));
        cx.simulate_keystrokes("down enter");
        launcher.read_with(cx, |l, _| assert_eq!(l.model.mode, Mode::Emoji));
        cx.simulate_keystrokes("right down");
        launcher.read_with(cx, |l, _| assert_eq!(l.model.picked, 11));
        cx.simulate_keystrokes("escape");
        launcher.read_with(cx, |l, _| assert_eq!(l.model.mode, Mode::Apps));
        cx.simulate_keystrokes("enter");
        launcher.read_with(cx, |l, _| assert_eq!(l.model.mode, Mode::Clipboard));
    }
}
