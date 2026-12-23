use gpui::{Context, Div, FontWeight, SharedString, Window, div, prelude::*, rgb};

use super::{Action, Field, Live, Portal, Route, chrome::Layout, studio::StudioAction};
use crate::{
    databank::{Area, Child, GROUPS, Page, Topic, area_for, article_for},
    style::{CYAN, FRAME, MUTED, RULE, Tone, column, gradient, heading, row, u},
};

impl Portal {
    pub(super) fn databank_text(&self, page: Page, cx: &gpui::App) -> Option<String> {
        let article = article_for(page)?;
        Some(self.studio.reader(page).map_or_else(
            || {
                std::iter::once(article.title)
                    .chain(article.paragraphs.iter().copied())
                    .collect::<Vec<_>>()
                    .join("\n\n")
            },
            |saved| saved.read(cx).text(),
        ))
    }

    pub(super) fn databank(
        &mut self,
        page: Page,
        layout: Layout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let compact = layout.compact();
        if compact {
            let mut content = column().min_h_full();
            if page != Page::HOME {
                let label = if self.databank_browse {
                    "Hide Databank contents"
                } else {
                    "Browse Databank"
                };
                content = content.child(div().px(u(19.)).py(u(10.)).bg(rgb(0x060f19)).child(
                    self.button(
                        Action::DatabankBrowse,
                        label,
                        crate::style::Tone::Quiet,
                        window,
                        cx,
                    ),
                ));
            }
            if page == Page::HOME || self.databank_browse {
                content = content.child(self.databank_navigation(page, window, cx));
            }
            content.child(self.databank_reader(page, layout, window, cx))
        } else {
            let navigation = self.databank_navigation(page, window, cx);
            let reader = self.databank_reader(page, layout, window, cx);
            row()
                .items_start()
                .size_full()
                .child(
                    navigation
                        .w(u(if layout.narrow() { 245. } else { 307. }))
                        .h_full()
                        .flex_none()
                        .border_r_1()
                        .border_color(rgb(FRAME))
                        .id("databank-navigation")
                        .track_scroll(&self.databank_scroll)
                        .overflow_y_scroll(),
                )
                .child(
                    div()
                        .id("databank-reader")
                        .min_w_0()
                        .h_full()
                        .flex_1()
                        .track_scroll(&self.scroll)
                        .overflow_y_scroll()
                        .child(reader),
                )
        }
    }

    fn databank_navigation(
        &mut self,
        page: Page,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let query = self.value(Field::DatabankSearch, cx).trim().to_lowercase();
        let mut nav = column()
            .bg(rgb(0x060f19))
            .px(u(30.))
            .pt(u(45.))
            .pb(u(32.))
            .gap(u(16.))
            .child(self.control(
                heading("Databank", 24.).line_height(u(30.)),
                Action::DatabankOpen(Page::HOME),
                "Databank home",
                true,
                window,
                cx,
            ))
            .child(self.field(Field::DatabankSearch, cx));
        let mut matches = false;
        for (group, areas) in GROUPS {
            let mut section = column().gap(u(2.));
            let mut has_areas = false;
            for area in areas {
                if !area.matches(&query, |article| self.studio.matches(article, &query)) {
                    continue;
                }
                has_areas = true;
                section = section.child(self.databank_area(area, page, &query, window, cx));
            }
            if has_areas {
                matches = true;
                nav = nav.child(group_label(group)).child(section);
            }
        }
        if !matches {
            nav = nav.child(div().text_color(rgb(MUTED)).child("No Databank results."));
        }
        nav
    }

    fn databank_area(
        &mut self,
        area: &Area,
        selected: Page,
        query: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let include_all = area.title.to_lowercase().contains(query);
        let open = self.databank_branch_open(area.page, selected, query);
        let mut section = column().child(self.databank_row(
            NavRow {
                page: area.page,
                title: area.title.into(),
                selected,
                depth: 0,
                disclosure: query.is_empty().then_some(open),
            },
            window,
            cx,
        ));
        if open {
            for child in area.children() {
                match child {
                    Child::Entry(entry) if include_all || self.studio.matches(entry, query) => {
                        section = section.child(self.databank_row(
                            NavRow {
                                page: entry.page,
                                title: self.studio.title(entry).into(),
                                selected,
                                depth: 1,
                                disclosure: None,
                            },
                            window,
                            cx,
                        ));
                    }
                    Child::Topic(topic)
                        if include_all
                            || self.studio.matches(&topic.article, query)
                            || topic
                                .entries
                                .iter()
                                .any(|entry| self.studio.matches(entry, query)) =>
                    {
                        section = section.child(self.databank_topic(
                            topic,
                            selected,
                            query,
                            include_all,
                            window,
                            cx,
                        ));
                    }
                    _ => {}
                }
            }
        }
        section
    }

    fn databank_topic(
        &mut self,
        topic: &Topic,
        selected: Page,
        query: &str,
        include_all: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let page = topic.article.page;
        let open = self.databank_branch_open(page, selected, query);
        let mut section = column().child(self.databank_row(
            NavRow {
                page,
                title: self.studio.title(&topic.article).into(),
                selected,
                depth: 1,
                disclosure: (query.is_empty() && !topic.entries.is_empty()).then_some(open),
            },
            window,
            cx,
        ));
        if open {
            for entry in topic.entries {
                if !include_all && !self.studio.matches(entry, query) {
                    continue;
                }
                section = section.child(self.databank_row(
                    NavRow {
                        page: entry.page,
                        title: self.studio.title(entry).into(),
                        selected,
                        depth: 2,
                        disclosure: None,
                    },
                    window,
                    cx,
                ));
            }
        }
        section
    }

    pub(super) fn databank_branch_open(&self, branch: Page, selected: Page, query: &str) -> bool {
        !query.is_empty()
            || self
                .databank_expanded
                .get(&branch)
                .copied()
                .unwrap_or_else(|| branch.contains(selected))
    }

    fn databank_row(&mut self, item: NavRow, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let active = item.page == item.selected;
        let branch = item.page.contains(item.selected);
        let title = item.title.clone();
        let label = self.control(
            row()
                .flex_1()
                .min_w_0()
                .min_h(u(if item.depth == 0 { 38. } else { 33. }))
                .py(u(5.))
                .pl(u(8.))
                .text_size(u(if item.depth == 0 { 19. } else { 15. }))
                .line_height(u(19.))
                .when(active || item.depth == 0, |el| {
                    el.font_weight(FontWeight::SEMIBOLD)
                })
                .child(item.title),
            Action::DatabankOpen(item.page),
            if active {
                format!("{title}, current page")
            } else {
                title.to_string()
            },
            true,
            window,
            cx,
        );
        row()
            .ml(u(match item.depth {
                0 => 0.,
                1 => 12.,
                _ => 28.,
            }))
            .border_l_2()
            .border_color(if active || (branch && item.depth > 0) {
                rgb(CYAN).into()
            } else {
                gpui::transparent_black()
            })
            .when(active, |el| el.bg(rgb(0x132339)))
            .child(label)
            .when_some(item.disclosure, |el, open| {
                el.child(
                    self.control(
                        row()
                            .justify_center()
                            .flex_none()
                            .size(u(29.))
                            .text_size(u(19.))
                            .child(if open { "⌄" } else { "›" }),
                        Action::DatabankToggle(item.page),
                        format!("{} {}", if open { "Collapse" } else { "Expand" }, title),
                        true,
                        window,
                        cx,
                    ),
                )
            })
    }

    fn databank_reader(
        &mut self,
        page: Page,
        layout: Layout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let inset = if layout.compact() { 22. } else { 37. };
        let reader = column()
            .min_h_full()
            .w_full()
            .px(u(inset))
            .pt(u(if layout.compact() { 25. } else { 44. }))
            .pb(u(32.))
            .bg(gradient(145., 0x081933, 0x071227));
        if let Some(article) = article_for(page) {
            if self.studio.is_open() {
                return reader.child(self.article_studio(page, window, cx));
            }
            let saved = self.studio.reader(page);
            let mut actions = row().justify_end().flex_wrap().gap(u(8.)).pb(u(10.));
            if cfg!(target_arch = "wasm32") {
                actions = actions.child(self.button(
                    Action::SelectText,
                    "Select text",
                    Tone::Quiet,
                    window,
                    cx,
                ));
            }
            if self.live == Live::Samples {
                actions = actions.child(self.button(
                    Action::Studio(StudioAction::Open),
                    if self.studio.has_draft(page) {
                        "Resume editing"
                    } else {
                        "Edit article"
                    },
                    Tone::Plain,
                    window,
                    cx,
                ));
            }
            let mut reader = reader.when(
                self.live == Live::Samples || cfg!(target_arch = "wasm32"),
                |reader| reader.child(actions),
            );
            if let Some(saved) = saved {
                reader = reader.child(div().text_size(u(18.)).line_height(u(27.)).child(saved));
            } else {
                reader = reader.child(heading(article.title, 19.).line_height(u(24.)));
                for (index, paragraph) in article.paragraphs.iter().enumerate() {
                    reader = reader.child(
                        div()
                            .text_size(u(18.))
                            .line_height(u(25.))
                            .when(index > 0, |el| el.mt(u(25.)))
                            .child(*paragraph),
                    );
                }
            }
            if let Some(area) = area_for(page)
                && let Some(topic) = area
                    .topics
                    .iter()
                    .find(|topic| topic.article.page.contains(page))
            {
                let is_topic = topic.article.page == page;
                let mut links = column().mt(u(28.)).gap(u(5.));
                if is_topic && !topic.entries.is_empty() {
                    links = links.child(heading("In this topic", 18.));
                    for entry in topic.entries {
                        links = links.child(self.databank_reader_link(
                            entry.page,
                            self.studio.title(entry).to_owned(),
                            window,
                            cx,
                        ));
                    }
                } else if !is_topic {
                    links = links.child(self.databank_reader_link(
                        topic.article.page,
                        self.studio.title(&topic.article).to_owned(),
                        window,
                        cx,
                    ));
                }
                reader = reader.child(links);
            }
            reader
                .child(sample_label())
                .when(!self.notice.is_empty(), |el| el.child(self.notice_banner()))
                .when_some(self.studio.notice, |el, notice| {
                    el.child(div().text_color(rgb(CYAN)).text_size(u(13.)).child(notice))
                })
        } else if let Some(area) = area_for(page) {
            let mut reader = reader
                .gap(u(14.))
                .child(heading(area.title, 27.))
                .child(div().text_size(u(17.)).child(area.intro));
            for child in area.children() {
                let article = child.article();
                reader = reader.child(self.databank_reader_link(
                    article.page,
                    self.studio.title(article).to_owned(),
                    window,
                    cx,
                ));
            }
            reader.child(sample_label())
        } else {
            let mut reader = reader.gap(u(12.)).child(heading("Databank", 27.)).child(
                div()
                    .text_size(u(17.))
                    .child("Browse organization articles and branch guides."),
            );
            for (name, areas) in GROUPS {
                reader = reader.child(heading(name, 19.).mt(u(12.)));
                for area in areas {
                    reader =
                        reader.child(self.databank_reader_link(area.page, area.title, window, cx));
                }
            }
            reader.child(sample_label())
        }
    }

    fn databank_reader_link(
        &mut self,
        page: Page,
        title: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let title = title.into();
        self.control(
            row()
                .gap(u(10.))
                .py(u(5.))
                .text_color(rgb(CYAN))
                .child(title.clone())
                .child("›"),
            Action::Go(Route::Databank(page)),
            title,
            true,
            window,
            cx,
        )
    }
}

struct NavRow {
    page: Page,
    title: SharedString,
    selected: Page,
    depth: u8,
    disclosure: Option<bool>,
}

fn group_label(name: &'static str) -> Div {
    let rule = || div().h(u(1.)).flex_1().bg(rgb(RULE));
    row()
        .gap(u(8.))
        .pt(u(5.))
        .child(rule())
        .child(heading(name, 16.))
        .child(rule())
}

fn sample_label() -> Div {
    div()
        .mt(u(26.))
        .text_size(u(13.))
        .text_color(rgb(MUTED))
        .child("Databank preview · sample content")
}
