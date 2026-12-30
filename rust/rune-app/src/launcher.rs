use launcher_core::*;
use rune::tok::{TextStyle, motion};
use rune::{
    AppHandle, Color, Cx, El, GrowthSpec, Image, ImageCache, Key, KeyEvent, ScrollSpec, Shadow,
    SurfaceFit, SystemMaterial, TextEdit, Tx, Waker, col, el, row, text, text_input,
};

/// Room around the panel for its shadow.
pub const MARGIN: f32 = 60.0;
const RADIUS: f32 = 18.0;
const INK: Color = Color::WHITE;

pub struct Launcher {
    query: TextEdit,
    model: Model,
    icons: Vec<Image>,
    /// By index into `model.clips`; `None` for text.
    clip_images: Vec<Option<Image>>,
    cache: Option<ImageCache>,
    visible: bool,
    me: AppHandle<Launcher>,
}

impl Launcher {
    pub fn new(model: Model, me: AppHandle<Launcher>) -> Self {
        let mut query = TextEdit::new("");
        query.focused = true;
        Self {
            query,
            model,
            icons: Vec::new(),
            clip_images: Vec::new(),
            cache: None,
            visible: false,
            me,
        }
    }

    pub fn load_icons(&mut self, waker: Waker) {
        let cache = ImageCache::new(waker);
        self.icons = self
            .model
            .entries
            .iter()
            .map(|e| cache.load(e.icon_png.clone()))
            .collect();
        self.cache = Some(cache);
    }

    pub fn toggle(&mut self) {
        if self.visible {
            return self.hide();
        }
        self.model.reset();
        self.clear_field();
        self.query.focused = true;
        self.visible = true;
        self.me.open();
    }

    pub fn hide(&mut self) {
        self.visible = false;
        self.me.hide();
    }

    fn apply(&mut self, outcome: Outcome) {
        match outcome {
            Outcome::Stay => {}
            Outcome::Switched => self.clear_field(),
            Outcome::Hide => self.hide(),
        }
    }

    fn clear_field(&mut self) {
        self.query.clear();
        let cache = self.cache.as_ref();
        self.clip_images = self
            .model
            .clips
            .iter()
            .map(|clip| match clip {
                Clip::Image { png, .. } => cache.map(|c| c.load(png.clone())),
                Clip::Text(_) => None,
            })
            .collect();
    }

    fn activate(&mut self) {
        let outcome = self.model.activate();
        self.apply(outcome);
    }

    fn key(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
        let (right, down) = match event.key {
            Key::Down => (0, 1),
            Key::Up => (0, -1),
            Key::Right => (1, 0),
            Key::Left => (-1, 0),
            Key::Escape => {
                let outcome = self.model.back();
                self.apply(outcome);
                return true;
            }
            _ => return false,
        };
        let used = self.model.step(right, down);
        if used && self.model.mode == Mode::Emoji {
            tx.scroll_into_view(emoji_row_key(self.model.picked / EMOJI_COLUMNS));
        }
        used
    }

    fn row(&self, position: usize) -> El {
        let glyph = |emoji: &str| {
            el().size(32.0, 32.0)
                .center()
                .child(text(emoji).font(TextStyle::new(22.0, 400.0)))
        };
        let picture = |image: &Image| {
            el().size(32.0, 32.0)
                .pixels_fit(image.pixels(), SurfaceFit::Fit)
        };
        let (icon, title, hint) = match &self.model.items[position] {
            Item::App(i) => (
                picture(&self.icons[*i]),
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
        row()
            .key(format!("row-{position}"))
            .w_full()
            .h(ROW_HEIGHT)
            .px(12.0)
            .gap(12.0)
            .center_y()
            .radius(10.0)
            .fill(highlight(position == self.model.picked))
            .child(icon)
            .child(
                text(title)
                    .truncate()
                    .grow(1.0)
                    .font(TextStyle::new(15.0, 400.0))
                    .color(INK.alpha(0.92)),
            )
            .child(
                text(hint)
                    .font(TextStyle::new(12.0, 400.0))
                    .color(INK.alpha(0.45)),
            )
            .on_press(click(position))
    }

    fn preview(&self) -> El {
        let pane = col()
            .key("preview")
            .grow(1.0)
            .h_full()
            .padding(16.0)
            .radius(10.0)
            .clip_rounded(10.0)
            .fill(Color::BLACK.alpha(0.2));
        match (
            self.model.picked_clip(),
            self.model.items.get(self.model.picked),
        ) {
            (Some(Clip::Text(content)), _) => pane.child(
                text(content.as_ref())
                    .w_full()
                    .wrap()
                    .font(TextStyle::new(13.0, 400.0))
                    .color(INK.alpha(0.92)),
            ),
            (Some(Clip::Image { .. }), Some(Item::Clip(i))) => {
                pane.children(self.clip_images[*i].as_ref().map(|image| {
                    el().w_full()
                        .h_full()
                        .pixels_fit(image.pixels(), SurfaceFit::Fit)
                }))
            }
            _ => pane,
        }
    }

    fn emoji_row(&self, index: usize) -> El {
        let first = index * EMOJI_COLUMNS;
        let last = (first + EMOJI_COLUMNS).min(self.model.items.len());
        let side = (WIDTH - 2.0 * PADDING) / EMOJI_COLUMNS as f32;
        row()
            .w_full()
            .h(EMOJI_ROW_HEIGHT)
            .children((first..last).filter_map(|position| {
                let Item::Emoji(emoji) = self.model.items[position] else {
                    return None;
                };
                Some(
                    el().key(format!("emoji-{position}"))
                        .size(side, EMOJI_ROW_HEIGHT)
                        .center()
                        .radius(10.0)
                        .fill(highlight(position == self.model.picked))
                        .child(text(emoji).font(TextStyle::new(32.0, 400.0)))
                        .on_press(click(position)),
                )
            }))
    }

    fn results(&self) -> El {
        let rows = || (0..self.model.items.len()).map(|i| self.row(i));
        match self.model.mode {
            Mode::Apps => col().key("apps").w_full().children(rows()),
            Mode::Clipboard => row()
                .key("clipboard")
                .w_full()
                .h_full()
                .gap(8.0)
                .child(col().w(300.0).children(rows()))
                .child(self.preview()),
            Mode::Emoji => col()
                .key("emoji")
                .w_full()
                .h_full()
                .scroll(ScrollSpec::default())
                .child(
                    col()
                        .key("emoji-rows")
                        .w_full()
                        .growth(GrowthSpec::default())
                        .virtual_rows(
                            self.model.emoji_rows(),
                            EMOJI_ROW_HEIGHT,
                            |_: &Launcher, i| emoji_row_key(i).into(),
                            |s: &Launcher, i| s.emoji_row(i),
                        ),
                ),
        }
    }
}

fn emoji_row_key(row: usize) -> String {
    format!("emoji-row-{row}")
}

fn highlight(on: bool) -> Color {
    if on {
        INK.alpha(0.14)
    } else {
        Color::TRANSPARENT
    }
}

fn click(position: usize) -> impl Fn(&mut Launcher) + 'static {
    move |s| {
        s.model.picked = position;
        s.activate();
    }
}

pub fn view(s: &Launcher, _: &mut Cx<Launcher>) -> El {
    let field = text_input(&s.query, TextStyle::new(20.0, 400.0))
        .key("query")
        .label("Search")
        .single_line()
        .grow(1.0)
        .color(INK.alpha(0.92))
        .placeholder(s.model.mode.placeholder(), INK.alpha(0.4))
        .on_edit(|s: &mut Launcher| &mut s.query)
        .on_input_change(|s: &mut Launcher, tx: &mut Tx| {
            let height = s.model.height();
            s.model.set_query(&s.query.text);
            // Rune applies typing at once, which suits the results. Only a new height should glide.
            if s.model.height() != height {
                tx.animated();
            }
        })
        .on_input_key(Launcher::key)
        .on_submit(|s: &mut Launcher, _: &mut Tx| s.activate());
    let content = col()
        .key("content")
        .w_full()
        .h_full()
        .radius(RADIUS)
        .clip_rounded(RADIUS)
        .fill(
            rune::color::hex("#1c1c20")
                .unwrap_or(Color::BLACK)
                .alpha(0.6),
        )
        .border(1.0, INK.alpha(0.12))
        .child(row().h(FIELD_HEIGHT).px(20.0).center_y().child(field))
        .child(el().h(1.0).w_full().fill(INK.alpha(0.1)))
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .padding(PADDING)
                .child(s.results()),
        );
    // The glass is an element, so only the panel follows the spring and the window stays put.
    let panel = el()
        .key("panel")
        .absolute(MARGIN, MARGIN)
        .size(WIDTH, s.model.height())
        .radius(RADIUS)
        .motion(motion::SETTLE)
        .box_shadow(Shadow::core_animation(
            0.0,
            0.5,
            1.5,
            Color::BLACK.alpha(0.3),
        ))
        .box_shadow(Shadow::core_animation(
            0.0,
            12.0,
            24.0,
            Color::BLACK.alpha(0.35),
        ))
        .system_material(SystemMaterial::Glass)
        .child(content);
    // Clicks beside the panel still land in this larger window.
    el().key("root")
        .w_full()
        .h_full()
        .child(
            el().key("outside")
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .on_press(|s: &mut Launcher| s.hide()),
        )
        .child(panel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{App, AppSpec, Env, Runtime};
    use std::sync::Arc;

    #[test]
    fn searches_calculates_and_switches_modes() {
        let size = (WIDTH + 2.0 * MARGIN, MAX_HEIGHT + 2.0 * MARGIN);
        let app = App::new(AppSpec::<Launcher>::new(
            "Launcher",
            size,
            || unreachable!(),
            view,
        ));
        let mut launcher = Launcher::new(Model::new(installed(), Clipboard::demo()), app.handle());
        launcher.load_icons(Arc::new(|| {}));
        let mut rt = Runtime::new(
            launcher,
            view,
            size,
            Env {
                system_dark: true,
                scale: 2.0,
            },
        );
        rt.frame(0.0);
        let mut t = 0.0;
        let mut press = |rt: &mut Runtime<Launcher>, key: Key| {
            rt.key(KeyEvent {
                key,
                mods: Default::default(),
            });
            t += 0.1;
            rt.frame(t);
        };
        for c in "6*7".chars() {
            press(&mut rt, Key::Text(c.into()));
        }
        assert_eq!(rt.state.model.items, [Item::Answer("42".into())]);

        rt.update(|s, _| {
            s.model.reset();
            s.clear_field();
        });
        for c in "system set".chars() {
            press(&mut rt, Key::Text(c.into()));
        }
        let Item::App(i) = rt.state.model.items[0] else {
            panic!("expected an app")
        };
        assert_eq!(rt.state.model.entries[i].name, "System Settings");

        rt.update(|s, _| {
            s.model.reset();
            s.clear_field();
        });
        press(&mut rt, Key::Down);
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.model.mode, Mode::Emoji);
        press(&mut rt, Key::Right);
        press(&mut rt, Key::Down);
        assert_eq!(rt.state.model.picked, 11);
        press(&mut rt, Key::Escape);
        assert_eq!(rt.state.model.mode, Mode::Apps);
        press(&mut rt, Key::Enter);
        assert_eq!(rt.state.model.mode, Mode::Clipboard);
    }
}
