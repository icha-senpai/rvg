use gpui::{Context, Pixels, Point, Window, div, point, prelude::*, px, rgb, rgba};
use web_time::Instant;

use super::{Action, Field, Live, Portal, chrome::Layout, platform};
use crate::{
    model::Draft,
    style::{BLUE, FRAME, INPUT, MUTED, RED, RULE, SHELL, Tone, column, gradient, heading, row, u},
};

const OPEN_SECONDS: f32 = 0.28;
const CLOSE_SECONDS: f32 = 0.20;

pub(super) struct OperationDrawer {
    operation: Option<u64>,
    opened: Instant,
    closing: Option<Closing>,
    form_offset: Point<Pixels>,
}

struct Closing {
    started: Instant,
    from: f32,
    focus: Option<Action>,
}

impl OperationDrawer {
    pub(super) fn new(operation: Option<u64>) -> Self {
        Self {
            operation,
            opened: Instant::now(),
            closing: None,
            form_offset: point(px(0.), px(0.)),
        }
    }

    pub(super) fn is_closing(&self) -> bool {
        self.closing.is_some()
    }

    fn progress(&self) -> f32 {
        self.progress_at(Instant::now())
    }

    fn progress_at(&self, now: Instant) -> f32 {
        if let Some(closing) = &self.closing {
            let t = (now.duration_since(closing.started).as_secs_f32() / CLOSE_SECONDS).min(1.);
            closing.from * (1. - t * t)
        } else {
            let t = (now.duration_since(self.opened).as_secs_f32() / OPEN_SECONDS).min(1.);
            1. - (1. - t).powi(3)
        }
    }

    pub(super) fn close(&mut self, focus: Option<Action>) {
        if self.closing.is_none() {
            let started = Instant::now();
            self.closing = Some(Closing {
                from: self.progress_at(started),
                started,
                focus,
            });
        }
    }
}

impl Portal {
    pub(super) fn open_operation_drawer(
        &mut self,
        operation: Option<u64>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.live != Live::Samples || self.drawer.is_some() {
            return;
        }
        let existing = operation.and_then(|id| self.operation(id));
        if operation.is_some() && existing.is_none() {
            return;
        }
        self.draft = existing
            .as_ref()
            .map_or_else(Draft::default, Draft::for_operation);
        for field in Field::CREATOR {
            let value = match (&existing, field) {
                (Some(op), Field::Title) => op.title.clone(),
                (Some(op), Field::Location) => op.location.clone(),
                (Some(op), Field::Voice) => op.voice.clone(),
                (Some(op), Field::Version) => op.version.clone(),
                (Some(op), Field::Capacity) => {
                    op.capacity.map_or_else(String::new, |n| n.to_string())
                }
                (Some(op), Field::Cutoff) => {
                    op.cutoff.split_whitespace().next().unwrap_or("30").into()
                }
                (Some(op), Field::Description) => op.description.clone(),
                (Some(op), Field::Attention) => op.attention.clone(),
                _ => field.setup().2.into(),
            };
            self.clear(field, &value, window, cx);
        }
        self.account = None;
        self.draft_view = None;
        self.role_notice = "";
        self.creator_notice = "";
        self.drawer_scroll.set_offset(point(px(0.), px(0.)));
        self.drawer = Some(OperationDrawer::new(operation));
        self.focus_after_render = Some(Action::DismissDrawer);
        window.focus(&self.drawer_focus, cx);
    }

    pub(super) fn close_operation_drawer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(drawer) = &mut self.drawer {
            let opener = drawer
                .operation
                .map_or(Action::OpenCreator, Action::EditOperation);
            drawer.close(Some(opener));
            platform::clear_creator_hash(self.route);
            window.focus(&self.root_focus, cx);
        }
    }

    pub(super) fn resume_operation_form(&mut self) {
        if let Some(drawer) = &self.drawer {
            self.drawer_scroll.set_offset(drawer.form_offset);
            self.draft_view = None;
            self.focus_after_render = Some(Action::Preview);
        }
    }

    pub(super) fn submit_operation(
        &mut self,
        action: Action,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(drawer) = self.drawer.as_ref().filter(|drawer| !drawer.is_closing()) else {
            return;
        };
        if self.live != Live::Samples {
            return;
        }
        let existing = drawer.operation;
        let id = existing.unwrap_or(self.sample.len() as u64 + 1);
        self.creator_notice = "";
        self.role_notice = "";
        let unsaved = self.value(Field::Role, cx).trim().to_string();
        if !unsaved.is_empty() {
            if let Err(message) = self.draft.add_role(&unsaved) {
                self.creator_notice = message;
                return;
            }
            self.clear(Field::Role, "", window, cx);
        }
        let mut op = match self.draft.operation(id, |field| self.value(field, cx)) {
            Ok(op) => op,
            Err(message) => {
                self.creator_notice = message;
                return;
            }
        };
        let query = self.value(Field::Search, cx).trim().to_lowercase();
        let old = if let Some(id) = existing {
            let Some(previous) = self.sample.iter_mut().find(|op| op.id == id) else {
                self.creator_notice = "This operation is no longer available.";
                return;
            };
            Some(previous)
        } else {
            None
        };
        if let Some(previous) = &old {
            op.preserve_session_state(previous);
        }
        if action == Action::Preview {
            if let Some(drawer) = &mut self.drawer {
                drawer.form_offset = self.drawer_scroll.offset();
            }
            self.draft_view = Some(op);
            self.drawer_scroll.set_offset(point(px(0.), px(0.)));
            self.focus_after_render = Some(Action::EditDraft);
            return;
        }
        let route = op.route();
        let matches = op.matches(self.joined_only, self.filter.checked_sub(1), &query);
        if let Some(previous) = old {
            *previous = op;
        } else {
            self.sample.push(op);
        }
        let focus = if matches {
            Action::ToggleOperation(route)
        } else {
            Action::OpenCreator
        };
        // Start closing before navigation so it keeps the same focus target.
        if let Some(drawer) = &mut self.drawer {
            drawer.close(Some(focus));
        }
        if matches {
            self.go(route, window, cx);
        } else {
            window.focus(&self.root_focus, cx);
        }
        let message = if existing.is_some() {
            "Operation updated in this preview session."
        } else {
            "Published to this preview session."
        };
        self.notice = if matches {
            message.into()
        } else {
            format!("{message} It is hidden by the current filters.")
        };
    }

    pub(super) fn advance_operation_drawer(&mut self, window: &Window) -> Option<f32> {
        let drawer = self.drawer.as_ref()?;
        let progress = drawer.progress();
        if let Some(closing) = &drawer.closing
            && progress <= 0.
        {
            self.focus_after_render = closing.focus;
            self.drawer = None;
            self.draft_view = None;
            return None;
        }
        if drawer.is_closing() || progress < 1. {
            window.request_animation_frame();
        }
        Some(progress)
    }

    pub(super) fn operation_drawer(
        &mut self,
        progress: f32,
        layout: Layout,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let width = if layout.compact() {
            layout.width
        } else {
            layout.width.min(880.)
        };
        let compact = width <= 600.;
        let inset = if compact { 16. } else { 26. };
        let editing = self
            .drawer
            .as_ref()
            .is_some_and(|drawer| drawer.operation.is_some());
        let preview = self.draft_view.clone();
        let heading_text = match (preview.is_some(), editing) {
            (true, _) => "Operation preview",
            (false, true) => "Edit operation",
            (false, false) => "Create operation",
        };
        let title = row()
            .justify_between()
            .gap(u(12.))
            .child(
                column()
                    .gap(u(5.))
                    .child(
                        div()
                            .text_size(u(12.))
                            .text_color(rgb(BLUE))
                            .child("OPERATIONS / PLANNING"),
                    )
                    .child(heading(heading_text, if compact { 24. } else { 32. }))
                    .child(
                        div()
                            .text_size(u(13.))
                            .text_color(rgb(MUTED))
                            .child("Sample session · no live changes"),
                    ),
            )
            .child(self.control(
                crate::style::button(Tone::Quiet).flex_none().child("×"),
                Action::DismissDrawer,
                "Close operation drawer",
                true,
                window,
                cx,
            ));
        let content_layout = Layout {
            width: width - 2. * inset,
            height: layout.height,
        };
        let content = if let Some(op) = &preview {
            self.operation_preview_body(op, content_layout, window, cx)
        } else {
            self.operation_form(content_layout, window, cx)
        };
        let footer = row()
            .justify_end()
            .flex_wrap()
            .gap(u(9.))
            .child(self.button(Action::CancelDrawer, "Cancel", Tone::Quiet, window, cx))
            .child(self.button(
                if preview.is_some() {
                    Action::EditDraft
                } else {
                    Action::Preview
                },
                if preview.is_some() {
                    "Back to edit"
                } else {
                    "Preview"
                },
                Tone::Plain,
                window,
                cx,
            ))
            .child(self.button(
                Action::Publish,
                if editing {
                    "Save changes"
                } else {
                    "Publish operation"
                },
                Tone::Primary,
                window,
                cx,
            ));
        div()
            .id("operation-drawer-layer")
            .absolute()
            .inset_0()
            .overflow_hidden()
            .occlude()
            .child(
                div()
                    .id("operation-drawer-scrim")
                    .absolute()
                    .inset_0()
                    .bg(rgba(((progress * 154.) as u32).min(154)))
                    .on_click(cx.listener(|portal, _, window, cx| {
                        portal.action(Action::DismissDrawer, window, cx)
                    })),
            )
            .child(
                column()
                    .id("operation-drawer")
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right(u(-width * (1. - progress)))
                    .w(u(width))
                    .min_h_0()
                    .bg(rgb(SHELL))
                    .border_l_1()
                    .border_color(rgb(FRAME))
                    .shadow_lg()
                    .occlude()
                    .role(gpui::Role::Dialog)
                    .aria_label(heading_text)
                    .track_focus(&self.drawer_focus)
                    .child(
                        div()
                            .flex_none()
                            .px(u(inset))
                            .py(u(if compact { 16. } else { 21. }))
                            .bg(gradient(120., 0x10264c, 0x071424))
                            .border_b_1()
                            .border_color(rgb(RULE))
                            .child(title),
                    )
                    .child(
                        div()
                            .id("operation-drawer-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .track_scroll(&self.drawer_scroll)
                            .child(content),
                    )
                    .child(
                        column()
                            .flex_none()
                            .gap(u(8.))
                            .px(u(inset))
                            .py(u(13.))
                            .bg(rgb(INPUT))
                            .border_t_1()
                            .border_color(rgb(RULE))
                            .when(!self.creator_notice.is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_color(rgb(RED))
                                        .text_size(u(14.))
                                        .child(self.creator_notice),
                                )
                            })
                            .child(footer),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn closing_mid_slide_starts_at_the_current_position() {
        let mut drawer = OperationDrawer::new(None);
        let opened = drawer.opened;
        assert_eq!(drawer.progress_at(opened), 0.);
        assert_eq!(drawer.progress_at(opened + Duration::from_secs(1)), 1.);
        let started = opened + Duration::from_millis(100);
        let from = drawer.progress_at(started);
        assert!(from > 0. && from < 1.);
        drawer.closing = Some(Closing {
            started,
            from,
            focus: None,
        });
        assert_eq!(drawer.progress_at(started), from);
        assert!(drawer.progress_at(started + Duration::from_millis(100)) < from);
        assert_eq!(drawer.progress_at(started + Duration::from_secs(1)), 0.);
    }
}
