use gpui::{
    Background, Div, PathBuilder, Rems, Styled, canvas, div, linear_color_stop, linear_gradient,
    point, prelude::*, px, rems, rgb,
};

pub const INK: u32 = 0x020a13;
pub const SHELL: u32 = 0x071424;
pub const PANEL: u32 = 0x0d183a;
pub const INPUT: u32 = 0x08162c;
pub const RULE: u32 = 0x34579d;
pub const FRAME: u32 = 0x4172f0;
pub const TEXT: u32 = 0xedf5ff;
pub const MUTED: u32 = 0x9ab3dd;
pub const BLUE: u32 = 0x82aaff;
pub const CYAN: u32 = 0x76dfff;
pub const RED: u32 = 0xfb838b;

pub fn u(pixels: f32) -> Rems {
    rems(pixels / 16.)
}

pub fn column() -> Div {
    div().flex().flex_col().min_w_0()
}
pub fn row() -> Div {
    div().flex().items_center().min_w_0()
}
pub fn heading(value: impl Into<gpui::SharedString>, size: f32) -> Div {
    div()
        .text_size(u(size))
        .font_weight(gpui::FontWeight::SEMIBOLD)
        .child(value.into())
}

#[derive(Clone, Copy)]
pub enum Cut {
    All,
    Opposite,
    Detail,
    End,
    Masthead,
}

// Paint the Penpot chamfers independently of the content. This is not a
// screenshot or a clip on interactive children: the path is just the frame.
pub fn frame(cut: Cut, amount: f32, line: u32, fill: impl Into<Background>) -> Div {
    let fill = fill.into();
    div().relative().child(
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let scale = window.rem_size() / px(16.);
                for (inset, color) in [(0., rgb(line).into()), (scale, fill)] {
                    let l = bounds.left() + px(inset);
                    let r = bounds.right() - px(inset);
                    let t = bounds.top() + px(inset);
                    let b = bounds.bottom() - px(inset);
                    if r <= l || b <= t {
                        continue;
                    }
                    let c = px(amount * scale).min((r - l) / 2.).min((b - t) / 2.);
                    let points = match cut {
                        Cut::All => vec![
                            point(l + c, t),
                            point(r - c, t),
                            point(r, t + c),
                            point(r, b - c),
                            point(r - c, b),
                            point(l + c, b),
                            point(l, b - c),
                            point(l, t + c),
                        ],
                        Cut::Opposite => vec![
                            point(l + c, t),
                            point(r, t),
                            point(r, b - c),
                            point(r - c, b),
                            point(l, b),
                            point(l, t + c),
                        ],
                        Cut::Detail => vec![
                            point(l + c, t),
                            point(r - c / 3., t),
                            point(r, t + c / 3.),
                            point(r, b),
                            point(l, b),
                            point(l, t + c),
                        ],
                        Cut::End => vec![
                            point(l, t),
                            point(r, t),
                            point(r, b - c),
                            point(r - c, b),
                            point(l, b),
                        ],
                        Cut::Masthead => vec![
                            point(l, t),
                            point(r, t),
                            point(r, b),
                            point(l + c, b),
                            point(l, b - c),
                        ],
                    };
                    let mut path = PathBuilder::fill();
                    path.add_polygon(&points, true);
                    if let Ok(path) = path.build() {
                        window.paint_path(path, color);
                    }
                }
            },
        )
        .absolute()
        .inset_0(),
    )
}

pub fn gradient(angle: f32, start: u32, end: u32) -> Background {
    linear_gradient(
        angle,
        linear_color_stop(rgb(start), 0.),
        linear_color_stop(rgb(end), 1.),
    )
}

pub fn panel() -> Div {
    frame(Cut::Opposite, 24., FRAME, rgb(PANEL))
}

#[derive(Clone, Copy)]
pub enum Tone {
    Plain,
    Primary,
    Success,
    Danger,
    Quiet,
    Selected,
}

impl Tone {
    pub fn colors(self) -> (u32, u32) {
        match self {
            Self::Plain => (0x4067b7, 0x0c1a33),
            Self::Primary => (0x3a79ff, 0x0c56fe),
            Self::Success => (0x53dc5d, 0x2b8638),
            Self::Danger => (0xf05466, 0xa81929),
            Self::Quiet => (0x29446c, 0x08162c),
            Self::Selected => (0x4172f0, 0x0a2146),
        }
    }
}

pub fn button(tone: Tone) -> Div {
    let (line, fill) = tone.colors();
    frame(Cut::End, 10., line, rgb(fill))
        .flex()
        .items_center()
        .justify_center()
        .gap(u(8.))
        .px(u(18.))
        .py(u(9.))
        .min_h(u(44.))
        .text_size(u(15.))
}

pub fn blank(value: &str) -> &str {
    if value.trim().is_empty() {
        "—"
    } else {
        value
    }
}
