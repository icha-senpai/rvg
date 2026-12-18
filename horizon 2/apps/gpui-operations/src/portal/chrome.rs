use gpui::{BoxShadow, Context, Div, KeyDownEvent, Window, div, point, prelude::*, px, rgb, rgba};

use super::{Account, Action, Live, Popup, Portal, Route};
use crate::{
    art::image,
    style::{
        BLUE, Cut, FRAME, INK, MUTED, RED, RULE, SHELL, TEXT, column, frame, gradient, heading,
        row, u,
    },
};

const NAV: [(&str, &str, f32); 8] = [
    ("Arrival", "arrival.webp", 26.),
    ("Operations", "operations.webp", 29.),
    ("Squadrons", "squadrons.webp", 37.),
    ("Databank", "databank.webp", 23.),
    ("Members", "members.webp", 34.),
    ("Merchandise", "merchandise.webp", 28.),
    ("Op Archive", "archive.webp", 31.),
    ("Admin", "admin.webp", 24.),
];

#[derive(Clone, Copy)]
pub(super) struct Layout {
    pub width: f32,
    pub height: f32,
}

impl Layout {
    pub fn compact(self) -> bool {
        self.width <= 760.
    }
    pub fn narrow(self) -> bool {
        self.width <= 1180.
    }
    pub fn vw(self, proportion: f32, min: f32, max: f32) -> f32 {
        (self.width.min(1920.) * proportion).clamp(min, max)
    }
}

impl Portal {
    fn sidebar(
        &mut self,
        expanded: bool,
        layout: Layout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let width = if expanded { 195. } else { 71. };
        let mut nav = column().gap(u(13.)).w_full().px(u(7.));
        for (index, &(label, asset, icon)) in NAV.iter().enumerate() {
            let route = match index {
                0 => Some(Route::Arrival),
                1 => Some(Route::Operations),
                _ => None,
            };
            let active = matches!((route, self.route), (Some(Route::Arrival), Route::Arrival))
                || (index == 1 && self.route != Route::Arrival);
            if index == 6 {
                nav = nav.child(div().h(u(1.)).w_full().bg(rgb(RULE)));
            }
            let tile = frame(
                Cut::All,
                if expanded { 8. } else { 6. },
                if active { RULE } else { 0x182e46 },
                rgb(if active { 0x0a2044 } else { 0x040e18 }),
            )
            .flex()
            .items_center()
            .gap(u(if expanded { 20. } else { 10. }))
            .w_full()
            .h(u(47.))
            .when(active, |tile| {
                tile.child(
                    image("arrival-glow.png")
                        .absolute()
                        .left(u(1.))
                        .top(u(1.))
                        .w(u(8.))
                        .h(u(45.)),
                )
            })
            .child(
                row()
                    .justify_center()
                    .w(u(if expanded { 48. } else { 55. }))
                    .child(image(asset).w(u(icon)).h(u(28.))),
            )
            .when(expanded, |tile| {
                tile.child(heading(label.to_uppercase(), 12.).font_weight(gpui::FontWeight::BOLD))
            });
            nav = if let Some(route) = route {
                nav.child(self.control(tile, Action::Nav(route), label, true, window, cx))
            } else {
                nav.child(tile)
            };
        }
        let toggle_label = if expanded {
            "Collapse navigation"
        } else {
            "Expand navigation"
        };
        let toggle = self.control(
            frame(Cut::Opposite, 8., RULE, rgb(0x08162c))
                .flex()
                .items_center()
                .justify_center()
                .absolute()
                .right_0()
                .top(u(89.))
                .w(u(25.))
                .h(u(42.))
                .text_size(u(18.))
                .child(if expanded { "‹" } else { "›" }),
            Action::Rail,
            toggle_label,
            true,
            window,
            cx,
        );
        column()
            .absolute()
            .top_0()
            .bottom_0()
            .left_0()
            .w(u(width))
            .border_1()
            .border_color(rgb(RULE))
            .bg(if expanded {
                gradient(180., 0x010b16, 0x041424)
            } else {
                rgb(0x000000).into()
            })
            .child(
                div()
                    .id("navigation-scroll")
                    .size_full()
                    .overflow_y_scroll()
                    .child(
                        column()
                            .min_h_full()
                            .when(expanded && layout.height > 760., |side| {
                                side.child(
                                    image("wing.webp")
                                        .absolute()
                                        .bottom_0()
                                        .left(u(2.))
                                        .right_0()
                                        .w_full()
                                        .h(u((layout.height - 654.).clamp(0., 425.)))
                                        .object_fit(gpui::ObjectFit::Contain),
                                )
                            })
                            .child(
                                row()
                                    .justify_center()
                                    .h(u(128.))
                                    .pt(u(if expanded { 2. } else { 36. }))
                                    .child(
                                        image("symbol.webp")
                                            .w(u(if expanded { 84. } else { 42. }))
                                            .h(u(if expanded { 74. } else { 36. })),
                                    ),
                            )
                            .when(expanded, |el| {
                                el.child(
                                    div()
                                        .absolute()
                                        .top(u(124.))
                                        .left(u(13.))
                                        .w(u(164.))
                                        .h(u(1.))
                                        .bg(gradient(90., 0x08152a, FRAME)),
                                )
                            })
                            .child(nav.mt(u(11.)))
                            .child(toggle),
                    ),
            )
    }

    fn masthead(
        &mut self,
        layout: Layout,
        expanded: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let compact = layout.compact();
        let inbox = self.control(
            div()
                .relative()
                .flex()
                .items_center()
                .justify_center()
                .w(u(if compact { 40. } else { 64. }))
                .h(u(if compact { 42. } else { 59. }))
                .child(image("inbox.webp").size(u(if compact { 23. } else { 36. })))
                .child(
                    row()
                        .absolute()
                        .right(u(0.))
                        .top(u(0.))
                        .justify_center()
                        .size(u(if compact { 17. } else { 24. }))
                        .rounded_full()
                        .bg(rgb(0x28dfff))
                        .text_color(rgb(0x031222))
                        .child(heading("3", 13.)),
                ),
            Action::Inbox,
            "Inbox, 3 example notifications",
            true,
            window,
            cx,
        );
        let profile = self.control(
            row()
                .border_l_1()
                .border_color(rgb(FRAME))
                .pl(u(layout.vw(0.022, 8., 42.)))
                .gap(u(15.))
                .child(
                    image("avatar.webp")
                        .size(u(if compact { 34. } else { 57. }))
                        .rounded_full(),
                )
                .when(layout.width > 1050., |element| {
                    element
                        .child(
                            column()
                                .gap(u(4.))
                                .text_color(rgb(0xff4545))
                                .child(heading("Preview_Pilot", 18.))
                                .child(div().text_size(u(12.)).child("DIRECTOR")),
                        )
                        .child("⌄")
                }),
            Action::Profile,
            "Preview pilot profile",
            true,
            window,
            cx,
        );
        frame(Cut::Masthead, 19., RULE, gradient(90., 0x020a13, 0x0a1827))
            .flex()
            .items_center()
            .flex_none()
            .h(u(83.))
            .ml(u(-16.))
            .pl(u(if expanded {
                layout.vw(0.02, 20., 38.) + 16.
            } else {
                25.
            }))
            .pr(u(
                layout.vw(0.042, 10., 81.) + (layout.width - 1920.).max(0.) / 2.
            ))
            .gap(u(layout.vw(
                if expanded { 0.033 } else { 0.065 },
                12.,
                if expanded { 63. } else { 126. },
            )))
            .child(
                image("wordmark.webp")
                    .w(u(layout.vw(
                        if compact { 0.32 } else { 0.15 },
                        98.,
                        if compact { 190. } else { 271. },
                    )))
                    .h(u(64.))
                    .flex_none(),
            )
            .when(!compact, |bar| {
                bar.child(
                    column()
                        .border_l_1()
                        .border_color(rgb(FRAME))
                        .pl(u(layout.vw(0.019, 13., 36.)))
                        .gap(u(1.))
                        .child(
                            heading(
                                if self.route == Route::Arrival {
                                    "ARRIVAL PLATFORM"
                                } else {
                                    "OPERATIONS"
                                },
                                17.,
                            )
                            .font_weight(gpui::FontWeight::BOLD),
                        )
                        .child(div().text_size(u(14.)).child("MEMBER PORTAL")),
                )
            })
            .child(
                row()
                    .ml_auto()
                    .flex_none()
                    .gap(u(layout.vw(0.026, 9., 50.)))
                    .child(inbox)
                    .child(profile),
            )
    }

    fn account_menu(&mut self, layout: Layout, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let menu = match self.account {
            Some(Account::Inbox) => column()
                .gap(u(8.))
                .child(heading("Inbox preview", 16.))
                .child("• Welcome to the Arrival Platform")
                .child("• Operations briefing")
                .child("• Squadron dispatch"),
            _ => column()
                .gap(u(8.))
                .child(heading("Preview profile", 16.))
                .child("This is example data, not a signed-in account."),
        };
        column()
            .absolute()
            .top(u(75.))
            .right(u(layout.vw(0.042, 12., 81.)))
            .w(u(240.))
            .border_1()
            .border_color(rgb(RULE))
            .shadow_lg()
            .bg(rgb(SHELL))
            .p(u(16.))
            .gap(u(12.))
            .child(menu)
            .child(self.button(
                Action::Close,
                "Close",
                crate::style::Tone::Quiet,
                window,
                cx,
            ))
    }
}

impl Render for Portal {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let scale = (viewport.width / px(1920.))
            .min(viewport.height / px(1080.))
            .max(1.);
        window.set_rem_size(px(16. * scale));
        let layout = Layout {
            width: (viewport.width / px(1.)) / scale,
            height: (viewport.height / px(1.)) / scale,
        };
        self.focused_layer.clear();
        self.foreground = false;
        let compact = layout.compact();
        let expanded = self.rail.unwrap_or(!compact);
        let rail = if expanded && !compact { 195. } else { 71. };
        let arrival = self.route == Route::Arrival;
        let light = if arrival { 0x0d3d73 } else { 0x24559d };
        let background = div()
            .absolute()
            .top(u(83.))
            .bottom_0()
            .left_0()
            .right_0()
            .overflow_hidden()
            .child(
                image(if arrival {
                    "planet.webp"
                } else {
                    "operations-background.jpg"
                })
                .absolute()
                .inset_0()
                .size_full()
                .object_fit(gpui::ObjectFit::Cover),
            )
            .when(!arrival, |el| {
                el.child(div().absolute().inset_0().bg(rgba(0x00000088)))
            });
        let skip = self.control(
            row()
                .absolute()
                .top(u(7.))
                .left(u(8.))
                .px(u(12.))
                .py(u(8.))
                .opacity(0.)
                .bg(rgb(SHELL))
                .child("Skip to main content"),
            Action::Skip,
            "Skip to main content",
            true,
            window,
            cx,
        );
        let content = match self.route {
            Route::Arrival => div(),
            Route::Operations => self.overview(layout, window, cx),
            Route::Details { id, live } => {
                if let Some(op) = self.operation(id).filter(|op| op.live == live) {
                    self.details(&op, false, layout, window, cx)
                } else {
                    self.unavailable(live, layout, window, cx)
                }
            }
            Route::Creator if self.live == Live::Samples => self.creator(layout, window, cx),
            Route::Draft if self.live == Live::Samples => {
                if let Some(op) = self.draft_view.clone() {
                    self.details(&op, true, layout, window, cx)
                } else {
                    self.creator(layout, window, cx)
                }
            }
            _ => self.overview(layout, window, cx),
        };
        let mut portal = column()
            .relative()
            .size_full()
            .font_family("Inter")
            .text_color(rgb(TEXT))
            .bg(rgb(INK))
            .id("horizon-portal")
            .tab_group()
            .track_focus(&self.root_focus)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                let mods = event.keystroke.modifiers;
                match event.keystroke.key.as_str() {
                    "tab" if !mods.control && !mods.alt && !mods.platform => {
                        this.tab(mods.shift, window, cx);
                        cx.stop_propagation();
                    }
                    "escape" if this.popup.is_some() || this.account.is_some() => {
                        this.action(Action::Close, window, cx);
                        cx.stop_propagation();
                    }
                    "enter"
                        if this.route == Route::Creator
                            && this.popup.is_none()
                            && this.fields[&super::Field::Role]
                                .read(cx)
                                .focus
                                .is_focused(window) =>
                    {
                        this.action(Action::AddRole, window, cx);
                        cx.stop_propagation();
                    }
                    _ => {}
                }
            }))
            .child(background)
            .child(
                column().flex_1().min_h_0().ml(u(rail)).child(
                    div().relative().flex_1().min_h_0().mt(u(83.)).child(
                        div()
                            .id("portal-scroll")
                            .absolute()
                            .inset_0()
                            .size_full()
                            .track_focus(&self.main_focus)
                            .overflow_y_scroll()
                            .track_scroll(&self.scroll)
                            .child(content),
                    ),
                ),
            );
        portal = portal.child(self.sidebar(expanded, layout, window, cx));
        let bar = self.masthead(layout, expanded, window, cx);
        portal = portal.child(div().absolute().top_0().left(u(rail)).right_0().child(bar));
        if self.account.is_some() && self.popup.is_none() {
            portal = portal.child(self.account_menu(layout, window, cx));
        }
        portal = portal
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .border_b_1()
                    .border_r_1()
                    .border_color(rgb(RULE))
                    .shadow(vec![BoxShadow {
                        color: rgb(light).into(),
                        offset: point(px(-3. * scale), px(-4. * scale)),
                        blur_radius: px(15. * scale),
                        spread_radius: px(-6. * scale),
                        inset: true,
                    }]),
            )
            .child(skip);
        if self.popup.is_some() {
            self.foreground = true;
            portal = portal.child(self.modal(layout, window, cx));
            self.foreground = false;
        }
        // Keep stable focus handles for controls on this board, not for every
        // live row ever seen. A popup can restore its opener on the next render.
        let current = self.operation_ids();
        self.controls.retain(|action, _| match action {
            Action::Join(id) | Action::Leave(id) | Action::Go(Route::Details { id, .. }) => {
                current.contains(id)
            }
            Action::Role(_) => matches!(self.popup, Some(Popup::Signup(..))),
            _ => true,
        });
        portal
    }
}

impl Portal {
    fn operation_ids(&self) -> Vec<u64> {
        self.rows().into_iter().map(|row| row.id).collect()
    }

    pub(super) fn mode(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let label = if self.live == Live::Samples {
            "Connect live"
        } else {
            "Connection settings"
        };
        row()
            .flex_wrap()
            .gap(u(12.))
            .text_size(u(13.))
            .child(
                div()
                    .text_color(rgb(if self.live == Live::Ready {
                        0x8ce59f
                    } else {
                        MUTED
                    }))
                    .child(if self.live == Live::Samples {
                        "Sample data".into()
                    } else {
                        format!("{} · {}", self.live.label(), self.database)
                    }),
            )
            .child(self.button(
                Action::ConnectSettings,
                label,
                crate::style::Tone::Plain,
                window,
                cx,
            ))
    }

    fn modal(
        &mut self,
        layout: Layout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let form = match self.popup.as_ref() {
            Some(Popup::Signup(id, signup)) => {
                let (id, signup) = (*id, signup.clone());
                self.signup_dialog(id, &signup, layout, window, cx)
            }
            Some(Popup::Connection) => self.connection_dialog(window, cx),
            Some(Popup::Select(select)) => self.select_dialog(*select, window, cx),
            Some(Popup::Schedule(picker)) => self.schedule_dialog(*picker, window, cx),
            Some(Popup::Share) => column()
                .gap(u(16.))
                .child(heading("Copy operation link", 24.))
                .child(self.field(super::Field::Share, cx))
                .child(
                    row()
                        .justify_end()
                        .gap(u(12.))
                        .child(self.button(
                            Action::Close,
                            "Close",
                            crate::style::Tone::Quiet,
                            window,
                            cx,
                        ))
                        .child(self.button(
                            Action::CopyFromDialog,
                            "Copy link",
                            crate::style::Tone::Primary,
                            window,
                            cx,
                        )),
                ),
            None => div(),
        };
        row()
            .absolute()
            .inset_0()
            .size_full()
            .bg(rgba(0x000000aa))
            .justify_center()
            .p(u(16.))
            .id("modal-layer")
            .track_focus(&self.modal_focus)
            .occlude()
            .child(
                crate::style::panel()
                    .flex()
                    .flex_col()
                    .w_full()
                    .max_w(u(607.))
                    .max_h(u(layout.height - 32.))
                    .child(
                        div()
                            .id("modal-scroll")
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.modal_scroll)
                            .child(
                                column()
                                    .p(u(if layout.compact() { 18. } else { 30. }))
                                    .child(form)
                                    .when(!self.dialog_notice.is_empty(), |el| {
                                        el.child(
                                            div()
                                                .pt(u(14.))
                                                .text_color(rgb(RED))
                                                .child(self.dialog_notice.clone()),
                                        )
                                    }),
                            ),
                    ),
            )
    }

    fn connection_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let mut form = column().gap(u(14.))
            .child(heading("Live Operations connection", 25.))
            .child(div().text_color(rgb(MUTED)).child("Use a trusted SpaceTimeDB instance with the Horizon 2 module and a short-lived member token. This preview does not store the token or sign in to Citizen iD."));
        for field in [
            super::Field::Server,
            super::Field::Database,
            super::Field::Token,
        ] {
            form = form.child(
                column()
                    .gap(u(6.))
                    .child(field.setup().0)
                    .child(self.field(field, cx)),
            );
        }
        form.child(
            row()
                .flex_wrap()
                .justify_end()
                .gap(u(10.))
                .child(self.button(
                    Action::UseSamples,
                    "Use samples",
                    crate::style::Tone::Plain,
                    window,
                    cx,
                ))
                .child(self.button(
                    Action::Close,
                    "Cancel",
                    crate::style::Tone::Plain,
                    window,
                    cx,
                ))
                .child(self.button(
                    Action::Connect,
                    "Connect",
                    crate::style::Tone::Primary,
                    window,
                    cx,
                )),
        )
    }

    fn select_dialog(
        &mut self,
        select: super::Select,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let selected = self.selected(select);
        let mut content = column().gap(u(10.)).child(heading(select.label(), 24.));
        for (index, label) in select
            .options()
            .iter()
            .enumerate()
            .filter(|(_, label)| !label.is_empty())
        {
            content = content.child(self.button(
                Action::Choose(select, index),
                format!("{} {label}", if selected == index { "●" } else { "○" }),
                if selected == index {
                    crate::style::Tone::Selected
                } else {
                    crate::style::Tone::Quiet
                },
                window,
                cx,
            ));
        }
        content.child(row().justify_end().child(self.button(
            Action::Close,
            "Cancel",
            crate::style::Tone::Plain,
            window,
            cx,
        )))
    }

    fn unavailable(
        &mut self,
        live: bool,
        layout: Layout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        column()
            .mx_auto()
            .max_w(u(900.))
            .p(u(layout.vw(0.04, 12., 72.)))
            .gap(u(16.))
            .child(
                row()
                    .flex_wrap()
                    .gap(u(12.))
                    .justify_between()
                    .child(self.button(
                        Action::Go(Route::Operations),
                        "← Operations",
                        crate::style::Tone::Plain,
                        window,
                        cx,
                    ))
                    .child(self.mode(window, cx)),
            )
            .child(crate::style::panel().p(u(25.)).text_color(rgb(BLUE)).child(
                if live && self.live != Live::Ready {
                    "Connect to the operation’s database to open this link."
                } else {
                    "Operation not visible in this preview."
                },
            ))
    }
}
