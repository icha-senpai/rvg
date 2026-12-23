//! Small GPUI text input for the preview's search, form, and connection fields.

use std::ops::Range;

use gpui::{
    Bounds, ClipboardItem, Context, ElementInputHandler, EntityInputHandler, FocusHandle,
    KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Point, TextAlign, TextRun, UTF16Selection,
    UnderlineStyle, Window, WrappedLine, canvas, div, fill, point, prelude::*, px, rems, rgb, size,
};
use unicode_segmentation::UnicodeSegmentation;

use super::{
    art::icon,
    model::Field,
    style::{Cut, FRAME, INPUT, frame, u},
};

pub struct TextField {
    pub focus: FocusHandle,
    field: Field,
    value: String,
    anchor: usize,
    caret: usize,
    marked: Option<Range<usize>>,
    layout: Option<Layout>,
    dragging: bool,
}

struct Layout {
    lines: Vec<WrappedLine>,
    origin: Point<Pixels>,
    line_height: Pixels,
}

impl Layout {
    fn position(&self, index: usize) -> Point<Pixels> {
        let (mut start, mut y) = (0, self.origin.y);
        for line in &self.lines {
            if index <= start + line.len() {
                let pos = line
                    .position_for_index(index - start, self.line_height)
                    .unwrap_or_default();
                return point(self.origin.x + pos.x, y + pos.y);
            }
            start += line.len() + 1;
            y += line.size(self.line_height).height;
        }
        self.origin
    }

    fn index(&self, position: Point<Pixels>) -> usize {
        let (mut start, mut y) = (0, self.origin.y);
        for line in &self.lines {
            let height = line.size(self.line_height).height;
            if position.y < y + height {
                let pos = point(
                    (position.x - self.origin.x).max(px(0.)),
                    (position.y - y).max(px(0.)),
                );
                return start
                    + line
                        .closest_index_for_position(pos, self.line_height)
                        .unwrap_or_else(|index| index);
            }
            start += line.len() + 1;
            y += height;
        }
        start.saturating_sub(1)
    }
}

impl TextField {
    pub fn new(field: Field, cx: &mut Context<Self>) -> Self {
        let initial = field.setup().2;
        Self {
            focus: cx.focus_handle().tab_index(0).tab_stop(true),
            field,
            value: initial.into(),
            caret: initial.len(),
            anchor: initial.len(),
            marked: None,
            layout: None,
            dragging: false,
        }
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn set(&mut self, value: &str, window: &Window, cx: &mut Context<Self>) {
        self.value = value.into();
        self.anchor = value.len();
        self.caret = value.len();
        self.marked = None;
        self.layout = None;
        self.changed(window, cx);
    }

    fn multiline(&self) -> bool {
        matches!(self.field, Field::Description | Field::Attention)
    }
    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.caret)..self.anchor.max(self.caret)
    }
    fn secret(&self) -> bool {
        self.field == Field::Token
    }
    fn writable(&self) -> bool {
        self.field != Field::Share
    }

    fn changed(&self, window: &Window, cx: &mut Context<Self>) {
        window.notify_text_input_changed(&self.focus);
        cx.notify();
    }

    fn moved(&self, window: &Window, cx: &mut Context<Self>) {
        window.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn select(&mut self, index: usize, extend: bool, window: &Window, cx: &mut Context<Self>) {
        self.caret = self.value.floor_char_boundary(index.min(self.value.len()));
        if !extend {
            self.anchor = self.caret;
        }
        self.moved(window, cx);
    }

    fn previous(&self) -> usize {
        self.value[..self.caret]
            .grapheme_indices(true)
            .next_back()
            .map_or(0, |(index, _)| index)
    }

    fn next(&self) -> usize {
        self.caret
            + self.value[self.caret..]
                .graphemes(true)
                .next()
                .map_or(0, str::len)
    }

    fn replacement(&mut self, range: Option<Range<usize>>, text: &str) -> Range<usize> {
        let range = range
            .map(|range| self.byte_range(range))
            .or(self.marked.clone())
            .unwrap_or(self.selection());
        let maximum = self.field.setup().3;
        let used = self.value.chars().count() - self.value[range.clone()].chars().count();
        let text: String = text
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .chars()
            .filter_map(|c| match c {
                '\n' if self.multiline() => Some(c),
                '\n' | '\t' => Some(' '),
                c if !c.is_control() => Some(c),
                _ => None,
            })
            .take(maximum.saturating_sub(used))
            .collect();
        let inserted = range.start..range.start + text.len();
        self.value.replace_range(range, &text);
        self.anchor = inserted.end;
        self.caret = inserted.end;
        self.layout = None;
        inserted
    }

    fn key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let mods = event.keystroke.modifiers;
        if mods.platform || mods.control {
            match key {
                "a" => {
                    self.anchor = 0;
                    self.caret = self.value.len();
                    self.moved(window, cx);
                }
                "c" | "x" => {
                    if !self.secret() && !self.selection().is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(
                            self.value[self.selection()].into(),
                        ));
                        if key == "x" && self.writable() {
                            self.replace_text_in_range(None, "", window, cx);
                        }
                    }
                }
                // GPUI Web delivers the browser paste event through the input handler.
                #[cfg(not(target_arch = "wasm32"))]
                "v" if self.writable() => {
                    if let Some(text) = cx.read_from_clipboard().and_then(|clip| clip.text()) {
                        self.replace_text_in_range(None, &text, window, cx);
                    }
                }
                _ => return,
            }
        } else {
            let selected = self.selection();
            match key {
                "left" | "right" => {
                    let left = key == "left";
                    let index = if !mods.shift && !selected.is_empty() {
                        if left { selected.start } else { selected.end }
                    } else if left {
                        self.previous()
                    } else {
                        self.next()
                    };
                    self.select(index, mods.shift, window, cx);
                }
                "home" | "end" => {
                    let index = if key == "home" {
                        self.value[..self.caret]
                            .rfind('\n')
                            .map_or(0, |index| index + 1)
                    } else {
                        self.value[self.caret..]
                            .find('\n')
                            .map_or(self.value.len(), |index| self.caret + index)
                    };
                    self.select(index, mods.shift, window, cx);
                }
                "up" | "down" if self.multiline() => {
                    if let Some(layout) = &self.layout {
                        let mut pos = layout.position(self.caret);
                        pos.y += layout.line_height * if key == "up" { -0.5 } else { 1.5 };
                        self.select(layout.index(pos), mods.shift, window, cx);
                    }
                }
                "backspace" | "delete" if self.writable() => {
                    if selected.is_empty() {
                        self.anchor = if key == "backspace" {
                            self.previous()
                        } else {
                            self.next()
                        };
                    }
                    self.replace_text_in_range(None, "", window, cx);
                }
                "enter" if self.multiline() => self.replace_text_in_range(None, "\n", window, cx),
                _ => return,
            }
        }
        cx.stop_propagation();
    }

    fn mouse_down(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus, cx);
        window.request_virtual_keyboard();
        self.dragging = true;
        self.select(
            self.index(event.position),
            event.modifiers.shift,
            window,
            cx,
        );
    }

    fn index(&self, position: Point<Pixels>) -> usize {
        self.layout
            .as_ref()
            .map_or(self.caret, |layout| layout.index(position))
            .min(self.value.len())
    }

    fn byte_range(&self, range: Range<usize>) -> Range<usize> {
        utf8(&self.value, range.start)..utf8(&self.value, range.end.max(range.start))
    }

    fn to_utf16(&self, range: Range<usize>) -> Range<usize> {
        self.value[..range.start].encode_utf16().count()
            ..self.value[..range.end].encode_utf16().count()
    }
}

fn utf8(value: &str, offset: usize) -> usize {
    let mut units = 0;
    for (index, ch) in value.char_indices() {
        units += ch.len_utf16();
        if units > offset {
            return index;
        }
    }
    value.len()
}

impl EntityInputHandler for TextField {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        actual: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.byte_range(range);
        *actual = Some(self.to_utf16(range.clone()));
        if self.secret() {
            Some("•".repeat(self.value[range].encode_utf16().count()))
        } else {
            Some(self.value[range].into())
        }
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.to_utf16(self.selection()),
            reversed: self.caret < self.anchor,
        })
    }

    fn set_selected_text_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.byte_range(range);
        self.anchor = range.start;
        self.caret = range.end;
        self.moved(window, cx);
    }

    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.value.encode_utf16().count())
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.clone().map(|range| self.to_utf16(range))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        self.changed(window, cx);
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.writable() {
            self.replacement(range, text);
            self.unmark_text(window, cx);
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selection: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.writable() {
            let inserted = self.replacement(range, text);
            if let Some(range) = selection {
                let text = &self.value[inserted.clone()];
                self.anchor = inserted.start + utf8(text, range.start);
                self.caret = inserted.start + utf8(text, range.end);
            }
            self.marked = (!inserted.is_empty()).then_some(inserted);
            self.changed(window, cx);
        }
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.byte_range(range);
        let layout = self.layout.as_ref()?;
        let first = layout.position(range.start);
        let last = layout.position(range.end);
        Some(Bounds::from_corners(
            first,
            point(last.x.max(first.x + px(1.)), last.y + layout.line_height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let index = self.value.floor_char_boundary(self.index(point));
        Some(self.value[..index].encode_utf16().count())
    }
}

impl Render for TextField {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let painted = entity.clone();
        let (label, placeholder, _, _) = self.field.setup();
        let multiline = self.multiline();
        let focus = self.focus.clone();
        let search = matches!(self.field, Field::Search | Field::DatabankSearch);
        let shell = if search {
            frame(Cut::All, 10., FRAME, rgb(INPUT))
        } else {
            div()
                .rounded_sm()
                .border_1()
                .border_color(rgb(FRAME))
                .bg(rgb(INPUT))
        };
        shell
            .id(("field", entity.entity_id()))
            .role(if self.secret() {
                gpui::Role::PasswordInput
            } else {
                gpui::Role::TextInput
            })
            .aria_label(label)
            .accessibility_id(label)
            .track_focus(&focus)
            .cursor(gpui::CursorStyle::IBeam)
            .w_full()
            .min_w_0()
            .px(u(if search { 24. } else { 13. }))
            .py_2()
            .flex()
            .items_center()
            .gap(u(12.))
            .min_h(u(if self.field == Field::Search {
                61.
            } else {
                44.
            }))
            .focus(|style| style.border_color(rgb(0x76dfff)))
            .on_key_down(cx.listener(Self::key))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::mouse_down))
            .on_mouse_move(
                cx.listener(|this, event: &gpui::MouseMoveEvent, window, cx| {
                    if this.dragging {
                        this.select(this.index(event.position), true, window, cx);
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.dragging = false),
            )
            .when(search, |el| {
                el.child(icon("search").size(u(22.)).flex_none())
            })
            .child(
                div().flex_1().min_w_0().overflow_hidden().child(
                    canvas(
                        move |bounds, window, cx| {
                            let input = entity.read(cx);
                            let empty = input.value.is_empty();
                            let secret = input.secret();
                            let display = if empty {
                                placeholder.into()
                            } else if secret {
                                "*".repeat(input.value.len())
                            } else {
                                input.value.clone()
                            };
                            let style = window.text_style();
                            let line_height = rems(1.5).to_pixels(window.rem_size());
                            let run = TextRun {
                                len: display.len(),
                                font: style.font(),
                                color: rgb(if empty { 0x91a6c8 } else { 0xf4f6fa }).into(),
                                background_color: None,
                                underline: None,
                                strikethrough: None,
                            };
                            let selected = input.selection();
                            let marked = input.marked.clone().unwrap_or_default();
                            let mut stops = [
                                0,
                                selected.start,
                                selected.end,
                                marked.start,
                                marked.end,
                                display.len(),
                            ];
                            stops.sort_unstable();
                            let runs: Vec<_> = stops
                                .windows(2)
                                .filter(|pair| pair[0] < pair[1])
                                .map(|pair| {
                                    let (start, end) = (pair[0], pair[1]);
                                    TextRun {
                                        len: end - start,
                                        background_color: (!secret && selected.contains(&start))
                                            .then(|| rgb(0x234985).into()),
                                        underline: marked.contains(&start).then_some(
                                            UnderlineStyle {
                                                color: None,
                                                thickness: px(1.),
                                                wavy: false,
                                            },
                                        ),
                                        ..run.clone()
                                    }
                                })
                                .collect();
                            let lines = window
                                .text_system()
                                .shape_text(
                                    display.into(),
                                    rems(1.).to_pixels(window.rem_size()),
                                    &runs,
                                    multiline.then_some(bounds.size.width),
                                    None,
                                )
                                .unwrap_or_default()
                                .into_vec();
                            let mut layout = Layout {
                                lines,
                                line_height,
                                origin: bounds.origin,
                            };
                            let pos = layout.position(input.caret);
                            if multiline {
                                layout.origin.y -=
                                    (pos.y + line_height - bounds.bottom()).max(px(0.));
                            } else {
                                layout.origin.x -= (pos.x + px(2.) - bounds.right()).max(px(0.));
                            }
                            layout
                        },
                        move |bounds, layout, window, cx| {
                            window.handle_input(
                                &focus,
                                ElementInputHandler::new(bounds, painted.clone()),
                                cx,
                            );
                            let mut pos = layout.origin;
                            for line in &layout.lines {
                                let _ = line.paint_background(
                                    pos,
                                    layout.line_height,
                                    TextAlign::Left,
                                    None,
                                    window,
                                    cx,
                                );
                                let _ = line.paint(
                                    pos,
                                    layout.line_height,
                                    TextAlign::Left,
                                    None,
                                    window,
                                    cx,
                                );
                                pos.y += line.size(layout.line_height).height;
                            }
                            let input = painted.read(cx);
                            if focus.is_focused(window) && input.selection().is_empty() {
                                let cursor = Bounds::new(
                                    layout.position(input.caret),
                                    size(px(1.5), layout.line_height),
                                );
                                window.paint_quad(fill(cursor, rgb(0x76dfff)));
                            }
                            painted.update(cx, |input, _| input.layout = Some(layout));
                        },
                    )
                    .w_full()
                    .h(rems(if multiline { 10.375 } else { 1.5 })),
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::utf8;

    #[test]
    fn utf16_offsets_clamp_to_scalar_boundaries() {
        let text = "A🙂Z";
        assert_eq!(
            (0..=5).map(|n| utf8(text, n)).collect::<Vec<_>>(),
            [0, 1, 1, 5, 6, 6]
        );
    }
}
