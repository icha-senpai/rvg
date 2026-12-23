use gpui::{AnyElement, App, Context, Div, Window, div, prelude::*, px, rgb};
use web_time::Instant;

use super::{Action, Field, Live, Portal, Route, Select, Signup, chrome::Layout};
use super::{
    motion::{CardSlide, Slide},
    platform,
};
use crate::{
    art::{icon, image},
    model::{AFFILIATIONS, Operation},
    sample_data,
    style::{
        BLUE, Cut, FRAME, INPUT, MUTED, PANEL, RED, RULE, Tone, blank, button, column, frame,
        heading, row, u,
    },
};

impl Portal {
    pub(super) fn notice_banner(&self) -> Div {
        frame(Cut::All, 8., RULE, rgb(INPUT))
            .px(u(18.))
            .py(u(12.))
            .text_color(rgb(0xffc3a2))
            .child(self.notice.clone())
    }

    pub(super) fn slide_operation_cards(&mut self, next: Route) {
        if platform::reduced_motion() {
            self.card_slides.clear();
            return;
        }
        let now = Instant::now();
        for (route, open) in [(self.route, false), (next, true)] {
            if matches!(route, Route::Details { .. }) {
                let card = self
                    .card_slides
                    .entry(route)
                    .or_insert_with(|| CardSlide::new(Slide::settled(!open, now)));
                let (from, _) = card.slide.sample(now);
                card.slide = Slide::new(from, open, now);
            }
        }
    }

    pub(super) fn overview(
        &mut self,
        layout: Layout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let actions = row()
            .flex_wrap()
            .justify_between()
            .gap(u(12.))
            .mb(u(layout.vw(0.0115, 16., 22.)))
            .child(self.mode(window, cx))
            .when(self.live == Live::Samples, |bar| {
                bar.child(
                    self.control(
                        button(Tone::Primary)
                            .min_h(u(56.))
                            .when(!layout.compact(), |el| el.min_w(u(270.)))
                            .text_size(u(18.))
                            .child(icon("plus").size(u(22.)).text_color(rgb(0xffffff)))
                            .child("Create operation"),
                        Action::OpenCreator,
                        "Create operation",
                        true,
                        window,
                        cx,
                    ),
                )
            });
        let mut segments = frame(Cut::All, 10., FRAME, rgb(INPUT)).flex().min_h(u(61.));
        for (label, joined) in [("Upcoming", false), ("Joined", true)] {
            let item = if joined == self.joined_only {
                frame(Cut::All, 9., RULE, rgb(0x052b6e))
            } else {
                div().text_color(rgb(MUTED))
            };
            segments = segments.child(
                self.control(
                    item.flex()
                        .items_center()
                        .justify_center()
                        .flex_1()
                        .px(u(5.))
                        .child(label),
                    Action::Filter(joined),
                    label,
                    true,
                    window,
                    cx,
                ),
            );
        }
        let search = self.field(Field::Search, cx);
        let branch = self.select_control(Select::Filter, true, window, cx);
        let filters = if layout.width <= 900. {
            column()
                .gap(u(10.))
                .child(segments.w_full())
                .child(search)
                .child(branch)
        } else {
            row()
                .gap(u(layout.vw(0.0245, 12., 47.)))
                .child(segments.flex_basis(u(0.)).flex_grow(446.).min_w(u(155.)))
                .child(
                    div()
                        .min_w(u(175.))
                        .flex_basis(u(0.))
                        .flex_grow(709.)
                        .child(search),
                )
                .child(
                    div()
                        .min_w(u(135.))
                        .flex_basis(u(0.))
                        .flex_grow(380.)
                        .child(branch),
                )
        };
        let margin = if layout.compact() {
            11.
        } else if layout.narrow() {
            layout.vw(0.035, 14., 46.)
        } else {
            layout.vw(0.058, 18., 117.)
        };
        let mut page = column()
            .mx_auto()
            .w_full()
            .max_w(u(1850.))
            .px(u(margin))
            .pt(u(layout.vw(0.04, 24., 74.)))
            .pb(u(40.))
            .child(actions)
            .child(filters.mb(u(34.)));
        if !self.notice.is_empty() {
            page = page.child(self.notice_banner().mb(u(14.)));
        }
        let query = self.value(Field::Search, cx).trim().to_lowercase();
        let mut rows = self.rows();
        let available = rows.iter().any(|row| row.route() == self.route);
        if self.live == Live::Samples {
            let created = rows.split_off(sample_data::TITLES.len());
            rows.splice(..0, created.into_iter().rev());
        }
        rows.retain(|row| row.matches(self.joined_only, self.filter.checked_sub(1), &query));
        let now = Instant::now();
        let mut moving = false;
        let mut finished_close = false;
        self.card_slides.retain(|route, card| {
            let (_, running) = card.slide.sample(now);
            let visible = rows.iter().any(|op| op.route() == *route);
            moving |= running && visible;
            finished_close |= !running && !card.slide.open && visible;
            visible && (running || card.slide.open)
        });
        if moving {
            window.request_animation_frame();
        }
        if finished_close {
            // A closing card above the focused disclosure can move it again
            // after the first focus reveal.
            self.reveal_focus.set(true);
        }
        if let Route::Details { live, .. } = self.route
            && !rows.iter().any(|row| row.route() == self.route)
        {
            page = page.child(
                frame(Cut::All, 8., RULE, rgb(INPUT))
                    .px(u(18.))
                    .py(u(12.))
                    .mb(u(14.))
                    .text_color(rgb(BLUE))
                    .child(if available {
                        "The open operation is hidden by the current filters."
                    } else if live && self.live != Live::Ready {
                        "Connect to the operation’s database to open this link."
                    } else {
                        "The linked operation isn’t available."
                    }),
            );
        }
        if rows.is_empty() {
            page = page.child(frame(Cut::All, 10., FRAME, rgb(PANEL)).p(u(22.)).child(
                match self.live {
                    Live::Samples | Live::Ready => "No operations match your filters.",
                    Live::Connecting => "Connecting to SpaceTimeDB…",
                    Live::Reconnecting => "Waiting for a fresh subscription…",
                    Live::Offline => "Connection unavailable. Reconnect or use samples.",
                },
            ));
        } else {
            let mut list = column().gap(u(22.));
            for op in &rows {
                list = list.child(self.card(op, layout, now, window, cx));
            }
            page = page.child(list);
        }
        page
    }

    fn card(
        &mut self,
        op: &Operation,
        layout: Layout,
        now: Instant,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let narrow = layout.narrow();
        let compact = layout.compact();
        let route = op.route();
        let expanded = self.route == route;
        let disclosure = if expanded {
            "Hide details"
        } else {
            "View operation"
        };
        let view = self.control(
            button(if expanded {
                Tone::Selected
            } else {
                Tone::Plain
            })
            .min_h(u(56.))
            .text_color(rgb(0x8aabff))
            .when(!compact, |el| el.min_w(u(layout.vw(0.1416, 165., 272.))))
            .justify_between()
            .child(disclosure)
            .child(
                icon(if expanded {
                    "chevron-up"
                } else {
                    "chevron-down"
                })
                .size(u(19.)),
            ),
            Action::ToggleOperation(route),
            format!("{disclosure}: {}", op.title),
            true,
            window,
            cx,
        );
        let actions = row()
            .flex_wrap()
            .gap(u(layout.vw(0.0155, 10., 30.)))
            .when(!compact, |el| el.justify_end())
            .child(self.signup_action(op, window, cx))
            .child(view);
        let info = column()
            .justify_center()
            .flex_1()
            .gap(u(5.))
            .child(
                div()
                    .text_color(rgb(MUTED))
                    .text_size(u(15.))
                    .child(op.kind),
            )
            .child(heading(op.title.clone(), layout.vw(0.013, 16., 25.)))
            .child(
                row()
                    .flex_wrap()
                    .gap(u(layout.vw(0.024, 12., 46.)))
                    .text_color(rgb(MUTED))
                    .text_size(u(layout.vw(0.0089, 14., 17.)))
                    .child(
                        row()
                            .gap(u(7.))
                            .child(icon("clock").size(u(18.)))
                            .child(op.starts.format("%H:%M").to_string()),
                    )
                    .child(
                        row()
                            .gap(u(7.))
                            .child(icon("crew").size(u(20.)))
                            .child(format!("{} joined", op.count())),
                    )
                    .child(
                        row()
                            .gap(u(7.))
                            .child(
                                image("avatar.webp")
                                    .size(u(layout.vw(0.0208, 28., 40.)))
                                    .rounded_sm(),
                            )
                            .child("Hosted by")
                            .child(div().text_color(rgb(RED)).child(op.leader.clone())),
                    ),
            );
        let header = row()
            .gap(u(layout.vw(0.0125, 10., 24.)))
            .child(date_badge(op, layout))
            .when(!compact, |row| {
                row.child(
                    image("squadrons.webp")
                        .w(u(layout.vw(0.038, 38., 73.)))
                        .h(u(56.))
                        .flex_none(),
                )
            })
            .child(info);
        let body = div()
            .min_h(u(158.))
            .px(u(layout.vw(0.015, 14., 29.)))
            .py(u(22.));
        let body = if narrow {
            body.flex()
                .flex_col()
                .gap(u(12.))
                .child(header)
                .child(actions)
        } else {
            body.flex()
                .items_center()
                .gap(u(18.))
                .child(header.flex_1())
                .child(actions.flex_none())
        };
        let summary = div()
            .relative()
            .min_w_0()
            .child(body)
            .when(self.linked_operation.get() == Some(route), |el| {
                let scroll = self.scroll.clone();
                let linked = self.linked_operation.clone();
                el.on_children_prepainted(move |children, window, _| {
                    let Some(summary) = children.first() else {
                        return;
                    };
                    let viewport = scroll.bounds();
                    // The first browser frame can have a zero-size viewport.
                    // Wait for real layout before consuming the link's reveal.
                    if linked.get() != Some(route)
                        || viewport.size.width <= px(0.)
                        || viewport.size.height <= px(0.)
                    {
                        return;
                    }
                    linked.set(None);
                    if summary.top() >= viewport.top() && summary.bottom() <= viewport.bottom() {
                        return;
                    }
                    let target = scroll.offset().y + viewport.top() + px(12.) - summary.top();
                    let scroll = scroll.clone();
                    window.on_next_frame(move |window, _| {
                        let mut offset = scroll.offset();
                        offset.y = target.clamp(-scroll.max_offset().y, px(0.));
                        scroll.set_offset(offset);
                        window.refresh();
                    });
                })
            })
            .when(op.signup.is_some() && !compact, |el| {
                el.child(
                    image("operation-joined.png")
                        .absolute()
                        .left(u(if narrow { -18. } else { -59. }))
                        .top(u(1.))
                        .bottom(u(1.))
                        .w(u(if narrow { 48. } else { 122. }))
                        .h_full(),
                )
            });
        let mut card = frame(
            Cut::All,
            10.,
            if expanded || (op.signup.is_some() && compact) {
                0x64d7ff
            } else {
                FRAME
            },
            rgb(PANEL),
        )
        .min_w_0()
        .child(summary);
        if expanded || self.card_slides.contains_key(&route) {
            let motion = self
                .card_slides
                .entry(route)
                .or_insert_with(|| CardSlide::new(Slide::settled(true, now)));
            let (progress, running) = motion.slide.sample(now);
            let height = motion.natural_height.clone();
            let body = div()
                .border_t_1()
                .border_color(rgb(RULE))
                .child(self.details_body(op, false, expanded && !running, layout, window, cx));
            let revealed = if running && (height.get().is_some() || expanded) {
                // Keep content at its natural height and animate only the clip.
                div()
                    .relative()
                    .overflow_hidden()
                    .h(height.get().unwrap_or(px(0.)) * progress)
                    .child(
                        body.absolute()
                            .left_0()
                            .right_0()
                            .top_0()
                            .opacity(0.65 + 0.35 * progress),
                    )
            } else {
                div().child(body)
            };
            card = card.child(revealed.on_children_prepainted(move |children, _, _| {
                if let Some(body) = children.first() {
                    height.set(Some(body.size.height));
                }
            }));
        }
        card
    }

    fn signup_action(
        &mut self,
        op: &Operation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !op.can_join() && op.signup.is_none() {
            return div()
                .text_size(u(14.))
                .text_color(rgb(MUTED))
                .child("Signups closed")
                .into_any_element();
        }
        let (action, label, tone) = if op.signup.is_some() {
            (Action::Leave(op.id), "Sign off", Tone::Danger)
        } else {
            (Action::Join(op.id), "Sign up", Tone::Success)
        };
        let pending = self.pending == Some(op.id);
        self.control(
            button(tone).min_h(u(56.)).min_w(u(126.)).child(if pending {
                "Updating…"
            } else {
                label
            }),
            action,
            label,
            self.pending.is_none(),
            window,
            cx,
        )
    }

    pub(super) fn operation_preview_body(
        &mut self,
        op: &Operation,
        layout: Layout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let title = row().gap(u(18.)).child(date_badge(op, layout)).child(
            column()
                .flex_1()
                .gap(u(7.))
                .child(heading(op.title.clone(), 25.))
                .child(div().text_color(rgb(MUTED)).child(affiliation(op)))
                .child(
                    div()
                        .text_size(u(13.))
                        .text_color(rgb(MUTED))
                        .child("Draft preview · not published"),
                ),
        );
        column()
            .bg(rgb(PANEL))
            .child(title.border_b_1().border_color(rgb(RULE)).p(u(22.)))
            .child(self.details_body(op, true, false, layout, window, cx))
    }

    fn details_body(
        &mut self,
        op: &Operation,
        preview: bool,
        interactive: bool,
        layout: Layout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let leader = self.leader(op, preview, interactive, layout, window, cx);
        let organization = affiliation(op);
        let briefing =
            column()
                .child(briefing(op, layout))
                .when(!preview && !organization.is_empty(), |el| {
                    el.child(
                        div()
                            .px(u(18.))
                            .pb(u(20.))
                            .text_size(u(14.))
                            .text_color(rgb(MUTED))
                            .child(organization),
                    )
                });
        let people = people(op);
        if layout.compact() {
            column()
                .child(leader.border_b_1().border_color(rgb(RULE)))
                .child(briefing)
                .child(people.border_t_1().border_color(rgb(RULE)))
        } else if layout.narrow() {
            column()
                .child(
                    div()
                        .flex()
                        .child(
                            leader
                                .w(u(175.))
                                .flex_none()
                                .border_r_1()
                                .border_color(rgb(RULE)),
                        )
                        .child(briefing.flex_1()),
                )
                .child(people.border_t_1().border_color(rgb(RULE)))
        } else {
            div()
                .flex()
                .when(preview, |el| el.min_h(u(760.)))
                .child(
                    leader
                        .w(u(layout.vw(0.151, 180., 316.)))
                        .flex_none()
                        .border_r_1()
                        .border_color(rgb(RULE)),
                )
                .child(briefing.flex_1())
                .child(
                    people
                        .w(u(layout.vw(0.192, 210., 402.)))
                        .flex_none()
                        .border_l_1()
                        .border_color(rgb(RULE)),
                )
        }
    }

    fn leader(
        &mut self,
        op: &Operation,
        preview: bool,
        interactive: bool,
        layout: Layout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let built_in = op.id <= sample_data::TITLES.len() as u64;
        let link_label = "Copy link";
        let link = self.control(
            button(Tone::Plain)
                .w_full()
                .justify_start()
                .opacity(if !preview && (op.live || built_in) {
                    1.
                } else {
                    0.5
                })
                .child(icon("link").size(u(18.)))
                .child(link_label),
            Action::CopyLink,
            link_label,
            interactive && (op.live || built_in),
            window,
            cx,
        );
        let calendar_label = "Add to calendar";
        let calendar = self.control(
            button(Tone::Plain)
                .w_full()
                .justify_start()
                .opacity(if preview { 0.5 } else { 1. })
                .child(icon("calendar").size(u(18.)))
                .child(calendar_label),
            Action::Calendar,
            calendar_label,
            interactive,
            window,
            cx,
        );
        column()
            .items_center()
            .gap(u(8.))
            .px(u(layout.vw(0.017, 14., 34.)))
            .py(u(24.))
            .child(heading("OPERATION LEADER", 16.).pb(u(14.)))
            .child(
                image(if op.leader == sample_data::LEADER {
                    "operation-leader.jpg"
                } else {
                    "avatar.webp"
                })
                .w_full()
                .max_w(u(162.))
                .h(u(143.))
                .object_fit(gpui::ObjectFit::Cover)
                .border_1()
                .border_color(rgb(0xbd3f52)),
            )
            .child(heading(op.leader.clone(), 17.))
            .child(
                div()
                    .text_color(rgb(RED))
                    .text_size(u(13.))
                    .child(if op.live { "HOST" } else { "DIRECTOR" }),
            )
            .child(
                column()
                    .w_full()
                    .border_t_1()
                    .border_color(rgb(RULE))
                    .pt(u(12.))
                    .mt(u(8.))
                    .gap(u(10.))
                    .child(link)
                    .child(calendar)
                    .when(cfg!(target_arch = "wasm32") && !preview, |actions| {
                        actions.child(
                            self.control(
                                button(Tone::Quiet)
                                    .w_full()
                                    .justify_start()
                                    .child("Select text"),
                                Action::SelectText,
                                "Select text from operation briefing",
                                interactive,
                                window,
                                cx,
                            ),
                        )
                    }),
            )
            .child(
                column()
                    .w_full()
                    .border_t_1()
                    .border_color(rgb(RULE))
                    .pt(u(12.))
                    .mt(u(8.))
                    .gap(u(10.))
                    .child(
                        div()
                            .text_size(u(12.))
                            .text_color(rgb(BLUE))
                            .child("OPERATION CONTROLS"),
                    )
                    .child(disabled("Run operation", Tone::Success))
                    .child(if !preview && self.live == Live::Samples {
                        self.control(
                            button(Tone::Plain).child("Edit operation"),
                            Action::EditOperation(op.id),
                            "Edit operation",
                            interactive,
                            window,
                            cx,
                        )
                    } else {
                        disabled("Edit operation", Tone::Plain).into_any_element()
                    }),
            )
    }

    fn select_control(
        &mut self,
        select: Select,
        filter: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let picked = select.options()[self.selected(select)];
        self.control(
            frame(Cut::All, if filter { 10. } else { 6. }, FRAME, rgb(INPUT))
                .flex()
                .items_center()
                .justify_between()
                .w_full()
                .px(u(14.))
                .gap(u(6.))
                .min_h(u(if filter { 61. } else { 44. }))
                .child(picked)
                .child(icon("chevron-down").size(u(18.))),
            Action::Select(select),
            format!("{}: {picked}", select.label()),
            true,
            window,
            cx,
        )
    }

    fn labeled(&mut self, field: Field, cx: &App) -> Div {
        column()
            .gap(u(7.))
            .flex_1()
            .child(field_label(field.setup().0))
            .child(self.field(field, cx))
    }

    fn labeled_select(
        &mut self,
        select: Select,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        column()
            .gap(u(7.))
            .flex_1()
            .child(field_label(select.label()))
            .child(self.select_control(select, false, window, cx))
    }

    pub(super) fn operation_form(
        &mut self,
        layout: Layout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let compact = layout.width <= 590.;
        let section = |title, subtitle, content| form_section(title, subtitle, content, layout);
        let mission = column()
            .gap(u(16.))
            .child(self.labeled(Field::Title, cx))
            .child(
                form_row(compact)
                    .child(self.labeled_select(Select::Branch, window, cx))
                    .child(self.labeled_select(Select::Kind, window, cx)),
            );
        let schedule = column()
            .gap(u(16.))
            .child(
                form_row(compact)
                    .child(self.date_field(window, cx))
                    .child(self.time_field(window, cx))
                    .when(!compact, |el| el.child(div().flex_1())),
            )
            .child(
                form_row(compact)
                    .child(self.labeled(Field::Location, cx))
                    .child(self.labeled(Field::Voice, cx))
                    .child(self.labeled(Field::Version, cx)),
            );
        let mut roles = row().flex_wrap().gap(u(8.));
        for (index, name) in self.draft.roles.clone().into_iter().enumerate() {
            roles = roles.child(
                self.control(
                    button(Tone::Quiet)
                        .py(u(5.))
                        .min_h(u(34.))
                        .child(format!("{name}   ×")),
                    Action::RemoveRole(index),
                    format!("Remove role: {name}"),
                    true,
                    window,
                    cx,
                ),
            );
        }
        let crew = column()
            .gap(u(16.))
            .child(
                form_row(compact || layout.narrow())
                    .child(self.labeled(Field::Capacity, cx))
                    .child(self.labeled_select(Select::Difficulty, window, cx))
                    .child(self.labeled(Field::Cutoff, cx))
                    .child(
                        column()
                            .flex_1()
                            .gap(u(7.))
                            .child(field_label("Visible to rank and above"))
                            .child(disabled("Member · not connected", Tone::Quiet)),
                    ),
            )
            .child(
                column()
                    .gap(u(8.))
                    .child(field_label("Roles"))
                    .child(roles)
                    .child(
                        row()
                            .flex_wrap()
                            .gap(u(8.))
                            .child(
                                div()
                                    .min_w(u(142.))
                                    .flex_1()
                                    .child(self.field(Field::Role, cx)),
                            )
                            .child(self.button(
                                Action::AddRole,
                                "+ Add role",
                                Tone::Plain,
                                window,
                                cx,
                            )),
                    )
                    .when(!self.role_notice.is_empty(), |el| {
                        el.child(div().text_color(rgb(RED)).child(self.role_notice))
                    }),
            )
            .child(
                self.control(
                    row()
                        .gap(u(8.))
                        .text_color(rgb(MUTED))
                        .child(checkmark(self.draft.allow_ships))
                        .child("Allow personal ships"),
                    Action::AllowShips,
                    "Allow personal ships",
                    true,
                    window,
                    cx,
                ),
            );
        let copy = column()
            .gap(u(16.))
            .child(self.labeled(Field::Description, cx))
            .child(self.labeled(Field::Attention, cx));
        let mut org = form_row(compact);
        for index in 0..AFFILIATIONS.len() {
            org = org.child(self.labeled_select(Select::Affiliation(index), window, cx));
        }
        let mut chips = row().flex_wrap().gap(u(8.));
        for (group, &(label, _)) in AFFILIATIONS.iter().enumerate() {
            let selected = self.draft.affiliations[group];
            if selected > 0 {
                let select = Select::Affiliation(group);
                let choice = select.options()[selected];
                chips = chips.child(
                    self.control(
                        button(Tone::Quiet)
                            .min_h(u(34.))
                            .child(format!("{label}: {choice}  ×")),
                        Action::Choose(select, 0),
                        format!("Remove {label}"),
                        true,
                        window,
                        cx,
                    ),
                );
            }
        }
        let organization = column().gap(u(14.)).child(org).child(chips);
        let extras = row()
            .flex_wrap()
            .justify_between()
            .gap(u(12.))
            .px(u(layout.vw(0.025, 16., 48.)))
            .py(u(26.))
            .child(
                row()
                    .flex_wrap()
                    .gap(u(8.))
                    .text_color(rgb(MUTED))
                    .child(checkmark(false))
                    .child("Announce operation in channel · Not connected")
                    .child(disabled("#Operations", Tone::Quiet)),
            )
            .child(disabled("Save as template", Tone::Plain));
        column()
            .child(section(
                "Mission",
                "Give your operation a clear objective.",
                mission,
            ))
            .child(section(
                "When & Where",
                "Set the rendezvous and start time.",
                schedule,
            ))
            .child(section("Crew", "Define who can join.", crew))
            .child(section("Briefing", "Prepare your crew.", copy))
            .child(section(
                "Organisation",
                "Optional affiliations. The preview does not read from the organisation directory.",
                organization,
            ))
            .child(extras)
    }

    pub(super) fn signup_dialog(
        &mut self,
        id: u64,
        signup: &Signup,
        layout: Layout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let mut form = column().gap(u(15.)).child(heading("Select your roles", 26.))
            .child(div().text_color(rgb(0xa4c4f0))
                .child("Choose any roles you prefer, or leave them unchecked. Your signup takes one player slot; preferences do not reserve role slots."));
        let op = self.operation(id);
        if let Some(op) = &op {
            let mut options = column().gap(u(10.));
            for group in op.roles.chunks(if layout.compact() { 1 } else { 2 }) {
                let mut pair = row().gap(u(10.));
                for role in group {
                    let checked = signup.preferences.contains(&role.id);
                    pair = pair.child(
                        self.control(
                            button(if checked { Tone::Selected } else { Tone::Quiet })
                                .flex_1()
                                .justify_start()
                                .child(checkmark(checked))
                                .child(role.name.clone()),
                            Action::Role(role.id),
                            format!("Role preference: {}", role.name),
                            true,
                            window,
                            cx,
                        ),
                    );
                }
                if !layout.compact() && group.len() == 1 {
                    pair = pair.child(div().flex_1());
                }
                options = options.child(pair);
            }
            form = if op.roles.is_empty() {
                form.child(
                    div()
                        .text_color(rgb(MUTED))
                        .child("No roles listed. You can still sign up."),
                )
            } else {
                form.child(options)
            };
            if op.allow_ships {
                let mut choices = row().flex_wrap().gap(u(8.));
                for ship in std::iter::once(None).chain((0..sample_data::HANGAR.len()).map(Some)) {
                    let label = ship.map_or("No ship", |index| sample_data::HANGAR[index]);
                    let selected = ship == signup.ship;
                    choices = choices.child(self.button(
                        Action::Ship(ship),
                        format!("{} {label}", if selected { "●" } else { "○" }),
                        if selected {
                            Tone::Selected
                        } else {
                            Tone::Quiet
                        },
                        window,
                        cx,
                    ));
                }
                form = form.child(
                    column()
                        .gap(u(8.))
                        .child(
                            row()
                                .gap(u(6.))
                                .child(image("personal-ship.png").size(u(36.)))
                                .child(heading("YOUR SHIP", 16.).text_color(rgb(BLUE))),
                        )
                        .child(
                            div()
                                .text_color(rgb(MUTED))
                                .child("Select from the sample hangar, or join without a ship."),
                        )
                        .child(choices),
                );
            }
        }
        let ready = op.as_ref().is_some_and(Operation::can_join);
        form.when(!ready, |el| {
            el.child(
                div()
                    .text_color(rgb(RED))
                    .child("Signups are no longer available."),
            )
        })
        .child(
            row()
                .justify_end()
                .flex_wrap()
                .gap(u(12.))
                .mt(u(8.))
                .child(self.button(Action::Close, "Cancel", Tone::Plain, window, cx))
                .child(self.control(
                    button(Tone::Success).min_w(u(154.)).child("Sign up"),
                    Action::ConfirmSignup,
                    "Confirm signup",
                    ready,
                    window,
                    cx,
                )),
        )
    }
}

fn date_badge(op: &Operation, layout: Layout) -> Div {
    column()
        .items_center()
        .justify_center()
        .flex_none()
        .w(u(if layout.compact() {
            54.
        } else {
            layout.vw(0.066, 70., 128.)
        }))
        .min_h(u(98.))
        .pr(u(layout.vw(0.012, 8., 23.)))
        .border_r_1()
        .border_color(rgb(0x4168a6))
        .child(
            div()
                .text_color(rgb(MUTED))
                .text_size(u(layout.vw(0.0089, 13., 17.)))
                .child(op.starts.format("%b").to_string().to_uppercase()),
        )
        .child(heading(
            op.starts.format("%d").to_string(),
            layout.vw(0.023, 28., 42.),
        ))
}

fn field_label(label: &'static str) -> Div {
    div().text_size(u(16.)).text_color(rgb(MUTED)).child(label)
}

fn form_row(compact: bool) -> Div {
    div().flex().gap(u(16.)).when(compact, |row| row.flex_col())
}

fn form_section(title: &'static str, subtitle: &'static str, content: Div, layout: Layout) -> Div {
    let stack = layout.width <= 900.;
    div()
        .flex()
        .gap(u(layout.vw(0.03, 16., 56.)))
        .when(stack, |el| el.flex_col())
        .px(u(layout.vw(0.025, 16., 48.)))
        .py(u(26.))
        .border_b_1()
        .border_color(rgb(RULE))
        .child(
            column()
                .gap(u(10.))
                .when(!stack, |el| {
                    el.w(u(layout.vw(0.123, 150., 236.))).flex_none()
                })
                .child(heading(title, layout.vw(0.0146, 20., 28.)))
                .child(
                    div()
                        .text_color(rgb(0xa4c4f0))
                        .text_size(u(layout.vw(0.01, 14., 19.)))
                        .child(subtitle),
                ),
        )
        .child(content.flex_1())
}

fn affiliation(op: &Operation) -> String {
    let mut affiliations = op
        .affiliations
        .iter()
        .flatten()
        .copied()
        .collect::<Vec<_>>();
    if op.affiliations[0].is_some() {
        format!("{} for: {}", op.kind, affiliations.join(" · "))
    } else {
        if !op.branch.is_empty() {
            affiliations.insert(0, op.branch);
        }
        affiliations.join(" · ")
    }
}

fn briefing_facts(op: &Operation) -> [(&'static str, String, String); 6] {
    let roles = op
        .roles
        .iter()
        .map(|r| r.name.as_str())
        .collect::<Vec<_>>()
        .join(", ");
    [
        (
            "calendar",
            "When".into(),
            op.starts.format("%d %b %Y · %H:%M UTC").to_string(),
        ),
        (
            "shield",
            "Operation type".into(),
            format!("{} · {}", op.kind, blank(&op.difficulty)),
        ),
        (
            "pin",
            if op.version.is_empty() {
                "Location".into()
            } else {
                format!("Location · {}", op.version)
            },
            blank(&op.location).into(),
        ),
        ("headset", "Voice channel".into(), blank(&op.voice).into()),
        ("crew", "Roles".into(), blank(&roles).into()),
        ("clock", "Signups close".into(), op.cutoff.clone()),
    ]
}

impl Operation {
    pub(super) fn briefing_text(&self) -> String {
        let mut facts = briefing_facts(self)
            .map(|(_, label, value)| format!("{label}: {value}"))
            .join("\n");
        if !self.description.is_empty() {
            facts.push_str(&format!("\n\nDescription\n{}", self.description));
        }
        if !self.attention.is_empty() {
            facts.push_str(&format!("\n\nAttention\n{}", self.attention));
        }
        format!("{}\n\n{facts}", self.title)
    }
}

fn briefing(op: &Operation, layout: Layout) -> Div {
    let facts = briefing_facts(op);
    let mut grid = column().gap(u(19.));
    for group in facts.chunks(if layout.compact() { 1 } else { 2 }) {
        let mut pair = div().flex().gap(u(10.));
        for (i, (glyph, label, value)) in group.iter().enumerate() {
            pair = pair.child(
                div()
                    .flex()
                    .flex_1()
                    .min_w_0()
                    .min_h(u(62.))
                    .gap(u(13.))
                    .when(i == 1, |el| {
                        el.border_l_1().border_color(rgb(RULE)).pl(u(14.))
                    })
                    .child(icon(glyph).size(u(layout.vw(0.023, 21., 44.))).flex_none())
                    .child(
                        column()
                            .flex_1()
                            .gap(u(5.))
                            .child(
                                div()
                                    .text_size(u(14.))
                                    .text_color(rgb(BLUE))
                                    .child(label.to_uppercase()),
                            )
                            .child(value.clone()),
                    ),
            );
        }
        grid = grid.child(pair);
    }
    column()
        .gap(u(20.))
        .px(u(layout.vw(0.015, 14., 30.)))
        .py(u(24.))
        .child(heading("OPERATION DETAILS", 16.).text_color(rgb(BLUE)))
        .child(grid)
        .child(
            column()
                .gap(u(22.))
                .border_t_1()
                .border_color(rgb(RULE))
                .pt(u(16.))
                .child(
                    column()
                        .min_h(u(if layout.compact() { 0. } else { 130. }))
                        .gap(u(7.))
                        .child(heading("Description", 16.).text_color(rgb(BLUE)))
                        .child(blank(&op.description).to_string()),
                )
                .child(
                    column()
                        .gap(u(7.))
                        .child(heading("Attention", 16.).text_color(rgb(BLUE)))
                        .child(blank(&op.attention).to_string()),
                ),
        )
}

fn people(op: &Operation) -> Div {
    let mut list = column();
    if let Some(signup) = &op.signup {
        let preferences = op.member_preferences(signup);
        let detail = if preferences.is_empty() {
            "No role preference".into()
        } else {
            format!("Prefers: {preferences}")
        };
        list = list.child(person(
            if op.live { "You" } else { "Preview_Pilot" },
            "avatar.webp",
            Some(detail),
            signup
                .ship
                .map(|index| format!("Ship: {}", sample_data::HANGAR[index])),
            false,
        ));
    }
    if op.live {
        if op.others > 0 {
            list = list.child(
                div()
                    .p(u(12.))
                    .child(format!("{} other signups", op.others)),
            );
        }
    } else {
        for name in ["Pheried", "Vega", "Rook"]
            .into_iter()
            .take(op.others as usize)
        {
            list = list.child(person(
                name,
                "operation-leader.jpg",
                None,
                None,
                name == op.leader,
            ));
        }
    }
    if op.count() == 0 {
        list = list.child(div().p(u(12.)).child("No signups yet."));
    }
    let count = op.capacity.map_or_else(
        || format!("{} joined", op.count()),
        |max| format!("{} / {max} joined", op.count()),
    );
    let summary = column()
        .gap(u(12.))
        .p(u(16.))
        .child(
            row()
                .justify_between()
                .flex_wrap()
                .gap(u(6.))
                .child(heading("PARTICIPANTS", 13.).text_color(rgb(BLUE)))
                .child(div().text_size(u(13.)).child(count)),
        )
        .when_some(op.capacity, |summary, max| {
            let fill = if max == 0 {
                0.
            } else {
                (op.count() as f32 / max as f32).min(1.)
            };
            summary.child(
                row()
                    .gap(u(10.))
                    .child(
                        div()
                            .flex_1()
                            .rounded_md()
                            .h(u(15.))
                            .bg(rgb(0x08132b))
                            .child(
                                div()
                                    .h_full()
                                    .rounded_md()
                                    .w(gpui::relative(fill))
                                    .bg(rgb(FRAME)),
                            ),
                    )
                    .child(
                        div()
                            .text_size(u(13.))
                            .text_color(rgb(MUTED))
                            .child(format!("{}%", (fill * 100.).floor() as u32)),
                    ),
            )
        });
    column().child(summary).child(list)
}

fn person(
    name: &str,
    avatar: &'static str,
    detail: Option<String>,
    ship: Option<String>,
    leader: bool,
) -> Div {
    row()
        .gap(u(10.))
        .px(u(16.))
        .py(u(12.))
        .border_t_1()
        .border_color(rgb(RULE))
        .child(
            image(avatar)
                .size(u(34.))
                .object_fit(gpui::ObjectFit::Cover),
        )
        .child(
            column()
                .flex_1()
                .child(name.to_owned())
                .when_some(detail, |el, detail| {
                    el.child(div().text_size(u(13.)).text_color(rgb(MUTED)).child(detail))
                })
                .when_some(ship, |el, ship| {
                    el.child(div().text_size(u(13.)).text_color(rgb(MUTED)).child(ship))
                }),
        )
        .when(leader, |el| {
            el.child(icon("leader").size(u(20.)).text_color(rgb(0xffc848)))
        })
}

fn disabled(label: &'static str, tone: Tone) -> Div {
    button(tone).opacity(0.5).child(label)
}

fn checkmark(checked: bool) -> Div {
    row()
        .justify_center()
        .size(u(14.))
        .flex_none()
        .rounded_sm()
        .border_1()
        .border_color(rgb(if checked { FRAME } else { 0x5c79a7 }))
        .bg(rgb(if checked { 0x3061d5 } else { INPUT }))
        .when(checked, |el| {
            el.child(icon("check").size(u(11.)).text_color(rgb(0xffffff)))
        })
}
