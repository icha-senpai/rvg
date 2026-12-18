use chrono::{Datelike, Months, NaiveDate, NaiveTime, Timelike};
use gpui::{AnyElement, Context, Div, Window, div, prelude::*, rgb};

use super::{Action, Popup, Portal};
use crate::{
    art::icon,
    model::now,
    style::{FRAME, INPUT, MUTED, Tone, button, column, heading, row, u},
};

const HOURS: [u32; 24] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
];
const MINUTES: [u32; 4] = [0, 15, 30, 45];

fn selected_time(hour: u32, minute: u32) -> Option<NaiveTime> {
    MINUTES
        .contains(&minute)
        .then(|| NaiveTime::from_hms_opt(hour, minute, 0))
        .flatten()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum ScheduleAction {
    OpenDate,
    OpenTime,
    MoveMonth(i32),
    Day(u32),
    Hour(u32),
    Minute(u32),
    BackToHour,
}

#[derive(Clone, Copy)]
pub(super) enum Picker {
    Date(NaiveDate), // Always the first day of the displayed month.
    Hour,
    Minute(u32),
}

fn first_day(date: NaiveDate) -> NaiveDate {
    date.with_day(1).expect("every month has a first day")
}

fn shift_month(month: NaiveDate, offset: i32) -> Option<NaiveDate> {
    let months = Months::new(offset.unsigned_abs());
    let shifted = if offset < 0 {
        month.checked_sub_months(months)
    } else {
        month.checked_add_months(months)
    };
    shifted.filter(|date| (1..=9999).contains(&date.year()))
}

fn month_grid(month: NaiveDate) -> [Option<NaiveDate>; 42] {
    let offset = month.weekday().num_days_from_monday() as usize;
    std::array::from_fn(|i| {
        (i >= offset)
            .then(|| month.with_day((i - offset + 1) as u32))
            .flatten()
    })
}

impl Portal {
    pub(super) fn schedule_action(
        &mut self,
        choice: ScheduleAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        use ScheduleAction as Pick;
        match (choice, self.popup.as_mut()) {
            (Pick::OpenDate, None) => {
                let date = self.draft.date.unwrap_or_else(|| now().date_naive());
                self.show_popup(
                    Popup::Schedule(Picker::Date(first_day(date))),
                    Action::Schedule(choice),
                    window,
                    cx,
                );
                self.focus_after_render = Some(Action::Schedule(Pick::Day(date.day())));
            }
            (Pick::OpenTime, None) => {
                self.show_popup(
                    Popup::Schedule(Picker::Hour),
                    Action::Schedule(choice),
                    window,
                    cx,
                );
                let hour = self
                    .draft
                    .time
                    .map_or_else(|| now().hour(), |time| time.hour());
                self.focus_after_render = Some(Action::Schedule(Pick::Hour(hour)));
            }
            (Pick::MoveMonth(step), Some(Popup::Schedule(Picker::Date(month)))) => {
                if let Some(next) = shift_month(*month, step) {
                    *month = next;
                }
            }
            (Pick::Day(day), Some(Popup::Schedule(Picker::Date(month)))) => {
                if let Some(date) = month.with_day(day) {
                    self.draft.date = Some(date);
                    self.close_popup(window, cx);
                }
            }
            (Pick::Hour(hour @ 0..=23), Some(Popup::Schedule(Picker::Hour))) => {
                self.popup = Some(Popup::Schedule(Picker::Minute(hour)));
                let minute = self.draft.time.map_or(MINUTES[0], |time| time.minute());
                self.focus_after_render = Some(Action::Schedule(Pick::Minute(minute)));
                self.reveal_focus.set(true);
            }
            (Pick::Minute(minute), Some(Popup::Schedule(Picker::Minute(hour)))) => {
                if let Some(time) = selected_time(*hour, minute) {
                    self.draft.time = Some(time);
                    self.close_popup(window, cx);
                }
            }
            (Pick::BackToHour, Some(Popup::Schedule(Picker::Minute(hour)))) => {
                self.focus_after_render = Some(Action::Schedule(Pick::Hour(*hour)));
                self.popup = Some(Popup::Schedule(Picker::Hour));
                self.modal_scroll
                    .set_offset(gpui::point(gpui::px(0.), gpui::px(0.)));
            }
            _ => {}
        }
    }

    pub(super) fn date_field(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let value = self.draft.date.map_or_else(
            || "Select date".into(),
            |date| date.format("%d %b %Y").to_string(),
        );
        self.schedule_field(
            "Date",
            value,
            "calendar",
            ScheduleAction::OpenDate,
            window,
            cx,
        )
    }

    pub(super) fn time_field(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let value = self.draft.time.map_or_else(
            || "Select start time".into(),
            |time| time.format("%H:%M").to_string(),
        );
        self.schedule_field(
            "Start time (UTC)",
            value,
            "clock",
            ScheduleAction::OpenTime,
            window,
            cx,
        )
    }

    fn schedule_field(
        &mut self,
        label: &'static str,
        value: String,
        glyph: &'static str,
        action: ScheduleAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let name = format!("{label}: {value}");
        column()
            .gap(u(7.))
            .flex_1()
            .child(div().text_size(u(16.)).text_color(rgb(MUTED)).child(label))
            .child(
                self.control(
                    row()
                        .w_full()
                        .min_h(u(44.))
                        .justify_between()
                        .gap(u(8.))
                        .px(u(13.))
                        .rounded_sm()
                        .border_1()
                        .border_color(rgb(FRAME))
                        .bg(rgb(INPUT))
                        .child(value)
                        .child(icon(glyph).size(u(19.)).flex_none()),
                    Action::Schedule(action),
                    name,
                    true,
                    window,
                    cx,
                ),
            )
    }

    pub(super) fn schedule_dialog(
        &mut self,
        picker: Picker,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        match picker {
            Picker::Date(month) => self.date_dialog(month, window, cx),
            Picker::Hour | Picker::Minute(_) => self.time_dialog(picker, window, cx),
        }
    }

    fn date_dialog(
        &mut self,
        month: NaiveDate,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        use ScheduleAction as Pick;
        let mut calendar = column().gap(u(7.));
        let mut weekdays = row().gap(u(4.));
        for label in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"] {
            weekdays = weekdays.child(
                div()
                    .flex_1()
                    .text_center()
                    .text_size(u(12.))
                    .text_color(rgb(MUTED))
                    .child(label),
            );
        }
        calendar = calendar.child(weekdays);
        let today = now().date_naive();
        for week in month_grid(month).as_chunks::<7>().0 {
            let mut days = row().gap(u(4.));
            for &date in week {
                if let Some(date) = date {
                    let selected = self.draft.date == Some(date);
                    let tone = if selected {
                        Tone::Primary
                    } else if date == today {
                        Tone::Selected
                    } else {
                        Tone::Quiet
                    };
                    days = days.child(self.choice(
                        Pick::Day(date.day()),
                        date.day().to_string(),
                        date.format("%A, %d %B %Y").to_string(),
                        tone,
                        window,
                        cx,
                    ));
                } else {
                    days = days.child(div().flex_1().h(u(35.)));
                }
            }
            calendar = calendar.child(days);
        }
        let calendar_header = row()
            .gap(u(4.))
            .child(self.month_button(month, -12, "«", "Previous year", window, cx))
            .child(self.month_button(month, -1, "‹", "Previous month", window, cx))
            .child(
                div()
                    .flex_grow(5.)
                    .min_w_0()
                    .text_center()
                    .child(month.format("%B %Y").to_string()),
            )
            .child(self.month_button(month, 1, "›", "Next month", window, cx))
            .child(self.month_button(month, 12, "»", "Next year", window, cx));
        column()
            .gap(u(14.))
            .child(heading("Select a date", 24.))
            .child(calendar_header)
            .child(calendar)
            .child(row().justify_end().child(self.button(
                Action::Close,
                "Cancel",
                Tone::Quiet,
                window,
                cx,
            )))
    }

    fn month_button(
        &mut self,
        month: NaiveDate,
        step: i32,
        symbol: &'static str,
        label: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.control(
            button(Tone::Quiet)
                .min_h(u(35.))
                .px(u(7.))
                .py(u(3.))
                .min_w(u(30.))
                .child(symbol),
            Action::Schedule(ScheduleAction::MoveMonth(step)),
            label,
            shift_month(month, step).is_some(),
            window,
            cx,
        )
    }

    fn time_dialog(&mut self, picker: Picker, window: &mut Window, cx: &mut Context<Self>) -> Div {
        use ScheduleAction as Pick;
        let (options, width, selected, label, hour): (&[u32], _, _, _, _) = match picker {
            Picker::Hour => (
                &HOURS,
                6,
                self.draft.time.map(|time| time.hour()),
                "Choose hour",
                None,
            ),
            Picker::Minute(hour) => (
                &MINUTES,
                MINUTES.len(),
                self.draft
                    .time
                    .filter(|time| time.hour() == hour)
                    .map(|time| time.minute()),
                "Choose minute",
                Some(hour),
            ),
            Picker::Date(_) => unreachable!("only time pickers use the time grid"),
        };
        let mut grid = column().gap(u(5.));
        for chunk in options.chunks(width) {
            let mut choices = row().gap(u(4.));
            for &number in chunk {
                let value = if hour.is_some() {
                    format!(":{number:02}")
                } else {
                    format!("{number:02}")
                };
                let name = hour.map_or_else(
                    || format!("{value} hours UTC"),
                    |h| format!("{h:02}{value} UTC"),
                );
                let action = if hour.is_some() {
                    Pick::Minute(number)
                } else {
                    Pick::Hour(number)
                };
                let tone = if selected == Some(number) {
                    Tone::Primary
                } else {
                    Tone::Quiet
                };
                choices = choices.child(self.choice(action, value, name, tone, window, cx));
            }
            grid = grid.child(choices);
        }
        let label = hour.map_or_else(
            || label.to_string(),
            |hour| format!("{label} for {hour:02}:––"),
        );
        column()
            .gap(u(14.))
            .child(heading("Start time (UTC)", 24.))
            .child(div().text_color(rgb(MUTED)).child(label))
            .child(grid)
            .child(
                row()
                    .justify_end()
                    .gap(u(8.))
                    .when(hour.is_some(), |footer| {
                        footer.child(self.button(
                            Action::Schedule(Pick::BackToHour),
                            "Back to hours",
                            Tone::Plain,
                            window,
                            cx,
                        ))
                    })
                    .child(self.button(Action::Close, "Cancel", Tone::Quiet, window, cx)),
            )
    }

    fn choice(
        &mut self,
        action: ScheduleAction,
        value: String,
        label: String,
        tone: Tone,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        self.control(
            button(tone)
                .min_h(u(35.))
                .min_w_0()
                .flex_1()
                .px(u(2.))
                .py(u(3.))
                .child(value),
            Action::Schedule(action),
            label,
            true,
            window,
            cx,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_picker_only_accepts_quarter_hours() {
        for hour in 0..24 {
            for minute in 0..60 {
                assert_eq!(
                    selected_time(hour, minute).is_some(),
                    matches!(minute, 0 | 15 | 30 | 45),
                );
            }
        }
        assert_eq!(selected_time(24, 0), None);
    }

    #[test]
    fn month_grid_aligns_monday_and_includes_leap_day_only_in_leap_years() {
        let feb = |year| NaiveDate::from_ymd_opt(year, 2, 1).unwrap();
        let leap = month_grid(feb(2028));
        assert_eq!(leap[0], None);
        assert_eq!(leap[1], Some(feb(2028)));
        assert_eq!(leap[29], NaiveDate::from_ymd_opt(2028, 2, 29));
        assert_eq!(leap.iter().flatten().count(), 29);
        assert_eq!(month_grid(feb(2029)).iter().flatten().count(), 28);
    }

    #[test]
    fn month_navigation_crosses_years_and_keeps_four_digit_dates() {
        let date = |year, month| NaiveDate::from_ymd_opt(year, month, 1).unwrap();
        assert_eq!(shift_month(date(2026, 12), 1), Some(date(2027, 1)));
        assert_eq!(shift_month(date(2026, 1), -1), Some(date(2025, 12)));
        assert_eq!(shift_month(date(2026, 2), 12), Some(date(2027, 2)));
        assert_eq!(shift_month(date(1, 1), -1), None);
        assert_eq!(shift_month(date(9999, 12), 1), None);
    }
}
