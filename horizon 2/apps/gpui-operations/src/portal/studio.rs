use std::{collections::HashMap, ops::Range, rc::Rc};

use crabtime_studio::{
    Field, Mark, Palette,
    document::{BlockKind, Document, https_link, title},
    field::SaveDraft,
};
use gpui::{
    App, Context, Div, Entity, FontWeight, SharedString, Window, div, point, prelude::*, px, rgb,
};

use super::{Action, Portal, Route};
use crate::{
    databank::{Article, Page, area_for, article_for},
    style::{
        BLUE, CYAN, Cut, INPUT, MUTED, RED, RULE, SHELL, Tone, button, column, frame, gradient,
        heading, row, u,
    },
};

const COLORS: Palette = Palette {
    surface: INPUT,
    border: RULE,
    muted: MUTED,
    accent: CYAN,
    link: 0xa6c6ff,
    warning: RED,
    overlay: SHELL,
    selection: 0x244a7d,
    code: 0x142740,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum StudioAction {
    Open,
    Close,
    Preview,
    Save,
    Styles,
    Style(usize),
    Mark(usize),
    Undo,
    Redo,
    Clear,
    Link,
    ApplyLink,
    RemoveLink,
    CancelPanel,
}

const STYLES: [(BlockKind, &str); 11] = [
    (BlockKind::Paragraph, "Paragraph"),
    (BlockKind::Heading, "Heading 1"),
    (BlockKind::Subheading, "Heading 2"),
    (BlockKind::Heading3, "Heading 3"),
    (BlockKind::Heading4, "Heading 4"),
    (BlockKind::Heading5, "Heading 5"),
    (BlockKind::Heading6, "Heading 6"),
    (BlockKind::Bullet, "Bulleted list"),
    (BlockKind::Numbered, "Numbered list"),
    (BlockKind::Quote, "Quote"),
    (BlockKind::Code, "Code block"),
];
const MARKS: [(Mark, &str, &str); 5] = [
    (Mark::Bold, "B", "Bold"),
    (Mark::Italic, "I", "Italic"),
    (Mark::Underline, "U", "Underline"),
    (Mark::Strike, "S", "Strikethrough"),
    (Mark::Highlight, "Highlight", "Highlight"),
];

#[derive(Default)]
pub(super) struct Studio {
    drafts: HashMap<Page, Draft>,
    saved: HashMap<Page, Saved>,
    mode: Mode,
    panel: Panel,
    pub notice: Option<&'static str>,
}

#[derive(Default)]
enum Mode {
    #[default]
    Read,
    Edit,
    Preview(Entity<Field>),
}

#[derive(Default)]
enum Panel {
    #[default]
    Closed,
    Styles,
    Link(LinkForm),
}

struct LinkForm {
    input: Entity<Field>,
    range: Range<usize>,
    generation: u64,
}

#[derive(Clone, PartialEq, Eq)]
struct Snapshot {
    title: String,
    document: Rc<Document>,
}

impl Snapshot {
    fn validate(&self) -> Result<(), &'static str> {
        if title(&self.title)?.is_empty() {
            return Err("Give the article a title before saving.");
        }
        if !self.document.has_content() {
            return Err("Add some content before saving.");
        }
        self.document.encode().map(|_| ())
    }

    fn reader(&self, cx: &mut Context<Portal>) -> Entity<Field> {
        cx.new(|cx| Field::article(&self.title, &self.document, cx).themed(COLORS))
    }
}

struct Saved {
    snapshot: Snapshot,
    reader: Entity<Field>,
    search_text: String,
}

impl Saved {
    fn new(snapshot: Snapshot, cx: &mut Context<Portal>) -> Self {
        let reader = snapshot.reader(cx);
        let search_text = crabtime_studio::document_chars(&snapshot.document)
            .into_iter()
            .collect::<String>()
            .to_lowercase();
        Self {
            snapshot,
            reader,
            search_text,
        }
    }
}

struct Draft {
    original: Snapshot,
    title: Entity<Field>,
    body: Entity<Field>,
}

impl Draft {
    fn new(original: Snapshot, cx: &mut Context<Portal>) -> Self {
        let title =
            cx.new(|cx| Field::input(&original.title, "Untitled article", cx).themed(COLORS));
        let body = cx.new(|cx| {
            Field::body(&original.document, cx)
                .themed(COLORS)
                .with_body_placeholder("Start writing your article…")
        });
        // Normalize the initial snapshot the same way as subsequent edits.
        let original = Snapshot {
            document: body.read(cx).summary().document.clone(),
            ..original
        };
        cx.observe(&title, |_, _, cx| cx.notify()).detach();
        cx.observe(&body, |_, _, cx| cx.notify()).detach();
        Self {
            original,
            title,
            body,
        }
    }

    fn snapshot(&self, cx: &App) -> Snapshot {
        Snapshot {
            title: self.title.read(cx).text().trim().into(),
            document: self.body.read(cx).summary().document.clone(),
        }
    }
}

impl Studio {
    pub fn close(&mut self) {
        self.mode = Mode::Read;
        self.panel = Panel::Closed;
        self.notice = None;
    }

    pub fn title<'a>(&'a self, article: &'a Article) -> &'a str {
        self.saved
            .get(&article.page)
            .map_or(article.title, |saved| &saved.snapshot.title)
    }

    pub fn matches(&self, article: &Article, query: &str) -> bool {
        self.saved.get(&article.page).map_or_else(
            || article.matches(query),
            |saved| {
                saved.snapshot.title.to_lowercase().contains(query)
                    || saved.search_text.contains(query)
            },
        )
    }

    pub fn reader(&self, page: Page) -> Option<Entity<Field>> {
        self.saved.get(&page).map(|saved| saved.reader.clone())
    }

    pub fn is_open(&self) -> bool {
        !matches!(self.mode, Mode::Read)
    }

    pub fn has_draft(&self, page: Page) -> bool {
        self.drafts.contains_key(&page)
    }
}

impl Portal {
    pub(super) fn studio_action(
        &mut self,
        action: StudioAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Route::Databank(page) = self.route else {
            return;
        };
        let Some(article) = article_for(page) else {
            return;
        };
        if action == StudioAction::Open {
            // This is a sample-session authoring flow, not a write permission.
            // Never show it as a live editor when Operations is connected.
            if self.live != super::Live::Samples {
                return;
            }
            let draft = self.studio.drafts.entry(page).or_insert_with(|| {
                let original = self.studio.saved.get(&page).map_or_else(
                    || Snapshot {
                        title: article.title.into(),
                        document: Rc::new(article.document()),
                    },
                    |saved| saved.snapshot.clone(),
                );
                Draft::new(original, cx)
            });
            let focus = draft.title.read(cx).focus.clone();
            self.studio.mode = Mode::Edit;
            self.studio.notice = None;
            self.scroll.set_offset(point(px(0.), px(0.)));
            window.on_next_frame(move |window, cx| window.focus(&focus, cx));
            return;
        }
        if !self.studio.is_open() {
            return;
        }
        let Some(draft) = self.studio.drafts.get(&page) else {
            return;
        };
        let body = draft.body.clone();
        let body_focus = body.read(cx).focus.clone();
        self.studio.notice = None;
        match action {
            StudioAction::Open => {}
            StudioAction::Close => {
                if draft.snapshot(cx) == draft.original {
                    self.studio.drafts.remove(&page);
                }
                self.studio.close();
                self.focus_after_render = Some(Action::Studio(StudioAction::Open));
                self.scroll.set_offset(point(px(0.), px(0.)));
            }
            StudioAction::Preview if matches!(self.studio.mode, Mode::Preview(_)) => {
                self.studio.mode = Mode::Edit;
                window.on_next_frame(move |window, cx| window.focus(&body_focus, cx));
            }
            StudioAction::Preview | StudioAction::Save => {
                if draft.title.read(cx).input_busy() || body.read(cx).input_busy() {
                    return;
                }
                let snapshot = draft.snapshot(cx);
                if let Err(error) = snapshot.validate() {
                    self.studio.notice = Some(error);
                    return;
                }
                if action == StudioAction::Save {
                    self.studio.saved.insert(page, Saved::new(snapshot, cx));
                    self.studio.drafts.remove(&page);
                    self.studio.close();
                    self.studio.notice = Some("Saved in this preview session.");
                    self.focus_after_render = Some(Action::Studio(StudioAction::Open));
                } else {
                    self.studio.mode = Mode::Preview(snapshot.reader(cx));
                    self.studio.panel = Panel::Closed;
                    self.focus_after_render = Some(Action::Studio(StudioAction::Preview));
                }
                self.scroll.set_offset(point(px(0.), px(0.)));
            }
            _ if !matches!(self.studio.mode, Mode::Edit) => {}
            StudioAction::Styles => {
                self.studio.panel = if matches!(self.studio.panel, Panel::Styles) {
                    Panel::Closed
                } else {
                    Panel::Styles
                };
            }
            StudioAction::Link => {
                let field = body.read(cx);
                let (range, current) = field.link_selection();
                if range.is_empty() {
                    self.studio.notice = Some("Select some article text to link.");
                    return;
                }
                let generation = field.generation();
                let current = current.unwrap_or_default().to_owned();
                let input = cx.new(|cx| Field::input(&current, "https://…", cx).themed(COLORS));
                let focus = input.read(cx).focus.clone();
                self.studio.panel = Panel::Link(LinkForm {
                    input,
                    range,
                    generation,
                });
                window.on_next_frame(move |window, cx| window.focus(&focus, cx));
            }
            StudioAction::ApplyLink | StudioAction::RemoveLink => {
                let Panel::Link(form) = &self.studio.panel else {
                    return;
                };
                if body.read(cx).generation() != form.generation {
                    self.studio.panel = Panel::Closed;
                    self.studio.notice = Some("The selection changed. Select the text again.");
                    return;
                }
                let url = form.input.read(cx).text();
                let next = (action == StudioAction::ApplyLink).then_some(url.trim());
                if next.is_some_and(|url| !https_link(url)) {
                    self.studio.notice = Some("Use a valid HTTPS link.");
                    return;
                }
                let range = form.range.clone();
                body.update(cx, |field, cx| field.set_link(range, next, cx));
                self.studio.panel = Panel::Closed;
                window.focus(&body_focus, cx);
            }
            StudioAction::CancelPanel => {
                self.studio.panel = Panel::Closed;
                window.focus(&body_focus, cx);
            }
            StudioAction::Style(_)
            | StudioAction::Mark(_)
            | StudioAction::Undo
            | StudioAction::Redo
            | StudioAction::Clear => {
                self.studio.panel = Panel::Closed;
                window.focus(&body_focus, cx);
                body.update(cx, |field, cx| match action {
                    StudioAction::Style(i) => field.set_kind(STYLES[i].0, cx),
                    StudioAction::Mark(i) => field.toggle(MARKS[i].0, cx),
                    StudioAction::Undo | StudioAction::Redo => {
                        field.restore(action == StudioAction::Redo, window, cx)
                    }
                    StudioAction::Clear => field.clear_formatting(cx),
                    _ => unreachable!(),
                });
            }
        }
    }

    pub(super) fn article_studio(
        &mut self,
        page: Page,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let draft = &self.studio.drafts[&page];
        let previewing = matches!(self.studio.mode, Mode::Preview(_));
        let dirty = draft.snapshot(cx) != draft.original;
        let title = draft.title.clone();
        let body = draft.body.clone();
        let word_count = body.read(cx).summary().words;
        let collection = area_for(page).map_or("Databank", |area| area.title);
        let status = if dirty {
            "UNSAVED CHANGES"
        } else {
            "SESSION DRAFT"
        };
        let top = frame(Cut::Detail, 22., RULE, gradient(110., 0x0b2542, 0x071424))
            .flex()
            .flex_col()
            .px(u(22.))
            .py(u(18.))
            .gap(u(14.))
            .child(
                row()
                    .justify_between()
                    .flex_wrap()
                    .gap(u(10.))
                    .child(caption(format!("DATABANK / {}", collection.to_uppercase())))
                    .child(badge(status, if dirty { 0xffc68f } else { CYAN })),
            )
            .child(
                row()
                    .justify_between()
                    .flex_wrap()
                    .gap(u(14.))
                    .child(
                        column()
                            .gap(u(4.))
                            .child(heading(
                                if previewing {
                                    "Reader preview"
                                } else {
                                    "Article Studio"
                                },
                                28.,
                            ))
                            .child(
                                div()
                                    .text_size(u(13.))
                                    .text_color(rgb(MUTED))
                                    .child("Sample session · nothing is published to Horizon."),
                            ),
                    )
                    .child(
                        row()
                            .flex_wrap()
                            .gap(u(8.))
                            .child(self.studio_button(
                                StudioAction::Close,
                                "Back to article",
                                Tone::Quiet,
                                window,
                                cx,
                            ))
                            .child(self.studio_button(
                                StudioAction::Preview,
                                if previewing {
                                    "Keep editing"
                                } else {
                                    "Preview"
                                },
                                Tone::Plain,
                                window,
                                cx,
                            ))
                            .child(self.studio_button(
                                StudioAction::Save,
                                "Save article",
                                Tone::Primary,
                                window,
                                cx,
                            )),
                    ),
            );
        let content = if let Mode::Preview(reader) = &self.studio.mode {
            column()
                .w_full()
                .px(u(18.))
                .py(u(20.))
                .child(reader.clone())
        } else {
            column()
                .child(
                    column()
                        .gap(u(7.))
                        .p(u(18.))
                        .child(caption("ARTICLE TITLE"))
                        .child(
                            div()
                                .text_size(u(23.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        ),
                )
                .child(self.studio_toolbar(&body, window, cx))
                .child(
                    column()
                        .gap(u(8.))
                        .p(u(18.))
                        .child(caption("ARTICLE BODY"))
                        .child(div().text_size(u(17.)).line_height(u(26.)).child(body)),
                )
        };
        column()
            .gap(u(14.))
            .child(top)
            .when_some(self.studio.notice, |el, notice| {
                el.child(
                    div()
                        .p(u(12.))
                        .border_l_2()
                        .border_color(rgb(RED))
                        .bg(rgb(0x251b27))
                        .text_color(rgb(RED))
                        .child(notice),
                )
            })
            .child(
                column()
                    .border_1()
                    .border_color(rgb(RULE))
                    .bg(rgb(SHELL))
                    .child(content)
                    .child(
                        row()
                            .justify_between()
                            .flex_wrap()
                            .gap(u(8.))
                            .px(u(18.))
                            .pb(u(16.))
                            .text_color(rgb(MUTED))
                            .text_size(u(12.))
                            .child(format!(
                                "{word_count} {}",
                                if word_count == 1 { "word" } else { "words" }
                            ))
                            .child("Ctrl+B / I / U · Ctrl+Z to undo · Ctrl+S to save"),
                    ),
            )
            .key_context("CrabTimeDashboard")
            .on_action(cx.listener(|portal, _: &SaveDraft, window, cx| {
                portal.action(Action::Studio(StudioAction::Save), window, cx);
            }))
    }

    fn studio_button(
        &mut self,
        action: StudioAction,
        label: &'static str,
        tone: Tone,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        self.button(Action::Studio(action), label, tone, window, cx)
    }

    fn studio_toolbar(
        &mut self,
        body: &Entity<Field>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let field = body.read(cx);
        let current = field.kind();
        let style = STYLES
            .iter()
            .find(|(kind, _)| Some(*kind) == current)
            .map_or("Mixed styles", |(_, name)| *name);
        let (undo, redo) = (field.can_undo(), field.can_redo());
        let active_marks = MARKS.map(|(mark, _, _)| field.mark_active(mark));
        let link_enabled = !field.link_selection().0.is_empty();
        let styles_open = matches!(self.studio.panel, Panel::Styles);
        let link_input = match &self.studio.panel {
            Panel::Link(form) => Some(form.input.clone()),
            _ => None,
        };
        let mut formats = row().flex_wrap().gap(u(3.));
        for (i, (_, label, name)) in MARKS.into_iter().enumerate() {
            let tone = if active_marks[i] {
                Tone::Selected
            } else {
                Tone::Quiet
            };
            formats = formats.child(self.control(
                button(tone).child(label),
                Action::Studio(StudioAction::Mark(i)),
                name,
                true,
                window,
                cx,
            ));
        }
        let mut toolbar = column()
            .gap(u(8.))
            .px(u(18.))
            .py(u(10.))
            .border_y_1()
            .border_color(rgb(RULE))
            .bg(rgb(0x0b1c30))
            .child(
                row()
                    .flex_wrap()
                    .gap(u(8.))
                    .child(
                        self.control(
                            button(if styles_open {
                                Tone::Selected
                            } else {
                                Tone::Plain
                            })
                            .child(format!("{style}  ⌄")),
                            Action::Studio(StudioAction::Styles),
                            "Paragraph style",
                            true,
                            window,
                            cx,
                        ),
                    )
                    .child(formats)
                    .child(
                        row()
                            .flex_wrap()
                            .gap(u(3.))
                            .child(self.control(
                                button(Tone::Quiet).child("Link"),
                                Action::Studio(StudioAction::Link),
                                "Edit selected link",
                                link_enabled,
                                window,
                                cx,
                            ))
                            .child(self.studio_button(
                                StudioAction::Clear,
                                "Clear",
                                Tone::Quiet,
                                window,
                                cx,
                            )),
                    )
                    .child(
                        row()
                            .flex_wrap()
                            .gap(u(3.))
                            .child(self.control(
                                button(Tone::Quiet).child("Undo"),
                                Action::Studio(StudioAction::Undo),
                                "Undo",
                                undo,
                                window,
                                cx,
                            ))
                            .child(self.control(
                                button(Tone::Quiet).child("Redo"),
                                Action::Studio(StudioAction::Redo),
                                "Redo",
                                redo,
                                window,
                                cx,
                            )),
                    ),
            );
        if styles_open {
            let mut tray = row().flex_wrap().gap(u(5.)).pt(u(4.));
            for (i, (kind, name)) in STYLES.into_iter().enumerate() {
                tray = tray.child(self.studio_button(
                    StudioAction::Style(i),
                    name,
                    if current == Some(kind) {
                        Tone::Selected
                    } else {
                        Tone::Quiet
                    },
                    window,
                    cx,
                ));
            }
            toolbar = toolbar.child(tray);
        }
        if let Some(input) = link_input {
            toolbar = toolbar.child(
                column()
                    .gap(u(8.))
                    .pt(u(4.))
                    .child(caption("LINK ADDRESS"))
                    .child(input)
                    .child(
                        row()
                            .flex_wrap()
                            .gap(u(5.))
                            .child(self.studio_button(
                                StudioAction::ApplyLink,
                                "Apply link",
                                Tone::Plain,
                                window,
                                cx,
                            ))
                            .child(self.studio_button(
                                StudioAction::RemoveLink,
                                "Remove link",
                                Tone::Quiet,
                                window,
                                cx,
                            ))
                            .child(self.studio_button(
                                StudioAction::CancelPanel,
                                "Cancel",
                                Tone::Quiet,
                                window,
                                cx,
                            )),
                    ),
            );
        }
        toolbar
    }
}

fn caption(label: impl Into<SharedString>) -> Div {
    div()
        .text_size(u(12.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(BLUE))
        .child(label.into())
}

fn badge(label: &'static str, color: u32) -> Div {
    div()
        .px(u(8.))
        .py(u(4.))
        .border_1()
        .border_color(rgb(RULE))
        .rounded_sm()
        .text_size(u(11.))
        .text_color(rgb(color))
        .font_weight(FontWeight::SEMIBOLD)
        .child(label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crabtime_studio::document::{Block, Marks, Span};

    #[test]
    fn article_save_validates_title_and_round_trips_rich_text() {
        let document = Rc::new(Document {
            blocks: vec![Block {
                kind: BlockKind::Heading,
                spans: vec![Span {
                    text: "Rendezvous".into(),
                    marks: Marks {
                        bold: true,
                        ..Marks::default()
                    },
                    link: Some("https://example.org/briefing".into()),
                }],
                ..Block::default()
            }],
        });
        let mut snapshot = Snapshot {
            title: " ".into(),
            document,
        };
        assert!(snapshot.validate().is_err());
        snapshot.title = "Operation guide".into();
        assert_eq!(snapshot.validate(), Ok(()));
        let saved = Document::decode(&snapshot.document.encode().unwrap()).unwrap();
        assert_eq!(*snapshot.document, saved);
        snapshot.document = Rc::new(Document::default());
        assert!(snapshot.validate().is_err());
    }
}
