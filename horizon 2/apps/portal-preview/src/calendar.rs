//! iCalendar export for the operation preview. Schedule values in the preview are UTC.

pub(super) fn event(
    uid: &str,
    stamp: &str,
    starts_at: &str,
    title: &str,
    location: &str,
    briefing: &str,
) -> String {
    let mut output = String::new();
    for line in [
        "BEGIN:VCALENDAR".into(),
        "VERSION:2.0".into(),
        "PRODID:-//Horizon Interstellar//Operations Preview//EN".into(),
        "BEGIN:VEVENT".into(),
        format!("UID:{uid}@horizon-preview"),
        format!("DTSTAMP:{stamp}"),
        format!("DTSTART:{starts_at}"),
        format!("SUMMARY:{}", text(title)),
        format!("LOCATION:{}", text(location)),
        format!("DESCRIPTION:{}", text(briefing)),
        "END:VEVENT".into(),
        "END:VCALENDAR".into(),
    ] {
        // Fold by octets without splitting a UTF-8 character (RFC 5545).
        let mut column = 0;
        for c in line.chars() {
            if column + c.len_utf8() > 75 {
                output.push_str("\r\n ");
                column = 1;
            }
            output.push(c);
            column += c.len_utf8();
        }
        output.push_str("\r\n");
    }
    output
}

fn text(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .replace('\n', "\\n")
        .replace(',', "\\,")
        .replace(';', "\\;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_escapes_fields_and_folds_utf8() {
        let title = format!("{}\r\nBEGIN:VALARM, test; back\\slash", "雪".repeat(30));
        let result = event(
            "sample-1",
            "20261216T120000Z",
            "20270102T183000Z",
            &title,
            "",
            "",
        );
        assert!(result.lines().all(|line| line.len() <= 75));
        let unfolded = result.replace("\r\n ", "");
        assert!(unfolded.contains(&format!(
            "SUMMARY:{}\\nBEGIN:VALARM\\, test\\; back\\\\slash",
            "雪".repeat(30)
        )));
        assert!(!unfolded.contains("\r\nBEGIN:VALARM"));
        assert!(unfolded.contains("DTSTART:20270102T183000Z\r\n"));
    }
}
