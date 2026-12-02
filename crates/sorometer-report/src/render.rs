use crate::budget::{Finding, FindingKind};
use crate::model::{Metric, Outcome, Report};

/// Output formats for `sorometer run` and `sorometer compare`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Table,
    Markdown,
    Json,
}

impl Format {
    pub fn from_name(name: &str) -> Option<Format> {
        match name {
            "table" => Some(Format::Table),
            "markdown" | "md" => Some(Format::Markdown),
            "json" => Some(Format::Json),
            _ => None,
        }
    }
}

const COLUMNS: [Metric; 6] = [
    Metric::Instructions,
    Metric::MemBytes,
    Metric::LedgerEntries,
    Metric::WriteBytes,
    Metric::EventsBytes,
    Metric::Fee,
];

fn header(metric: Metric) -> &'static str {
    match metric {
        Metric::Instructions => "CPU instructions",
        Metric::MemBytes => "Memory",
        Metric::ReadEntries => "Disk reads",
        Metric::WriteEntries => "Writes",
        Metric::LedgerEntries => "Entries",
        Metric::ReadBytes => "Read bytes",
        Metric::WriteBytes => "Write bytes",
        Metric::EventsBytes => "Event bytes",
        Metric::Fee => "Fee (stroops)",
    }
}

/// Groups digits in thousands: 1234567 -> "1,234,567".
pub fn thousands(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// A value with its share of the network limit, like "1,234 (3%)".
fn cell(report: &Report, metric: Metric, value: i64) -> String {
    match metric.limit(&report.limits) {
        Some(limit) if limit > 0 => {
            format!("{} ({}%)", thousands(value), value * 100 / limit)
        }
        _ => thousands(value),
    }
}

fn rows(report: &Report) -> Vec<Vec<String>> {
    report
        .measurements
        .iter()
        .map(|m| {
            let mut row = vec![m.name.clone()];
            match &m.outcome {
                Outcome::Ok => {
                    row.extend(COLUMNS.iter().map(|&c| cell(report, c, c.value(m))));
                }
                Outcome::Error { message } => {
                    row.push(format!("error: {message}"));
                    row.extend(std::iter::repeat_n(String::new(), COLUMNS.len() - 1));
                }
            }
            row
        })
        .collect()
}

fn headers() -> Vec<String> {
    let mut h = vec!["Call".to_string()];
    h.extend(COLUMNS.iter().map(|&c| header(c).to_string()));
    h
}

fn table(report: &Report) -> String {
    let headers = headers();
    let rows = rows(report);
    let mut widths: Vec<usize> = headers.iter().map(|h| h.len()).collect();
    for row in &rows {
        for (i, c) in row.iter().enumerate() {
            widths[i] = widths[i].max(c.len());
        }
    }
    let line = |cells: &[String]| {
        cells
            .iter()
            .enumerate()
            .map(|(i, c)| {
                if i == 0 {
                    format!("{c:<w$}", w = widths[i])
                } else {
                    format!("{c:>w$}", w = widths[i])
                }
            })
            .collect::<Vec<_>>()
            .join("  ")
            .trim_end()
            .to_string()
    };
    let mut out = vec![line(&headers)];
    out.extend(rows.iter().map(|r| line(r)));
    out.push(String::new());
    out.push(format!(
        "Percentages are of the per-transaction limit ({}).",
        report.limits.source
    ));
    out.join("\n")
}

/// Keeps a value inside one Markdown table cell.
fn markdown_cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

fn markdown(report: &Report) -> String {
    let headers = headers();
    let mut out = vec![
        format!("| {} |", headers.join(" | ")),
        format!("|{}", "---|".repeat(headers.len())),
    ];
    for row in rows(report) {
        let cells: Vec<String> = row.iter().map(|c| markdown_cell(c)).collect();
        out.push(format!("| {} |", cells.join(" | ")));
    }
    out.push(String::new());
    out.push(format!(
        "Percentages are of the per-transaction limit ({}).",
        report.limits.source
    ));
    out.join("\n")
}

/// Renders a report, followed by any findings from `budget::check`.
pub fn render(report: &Report, findings: &[Finding], format: Format) -> String {
    match format {
        Format::Json => serde_json::to_string_pretty(report).expect("reports always serialize"),
        Format::Table | Format::Markdown => {
            let mut out = if format == Format::Table {
                table(report)
            } else {
                markdown(report)
            };
            if !findings.is_empty() {
                out.push_str("\n\n");
                for f in findings {
                    let mark = match f.kind {
                        FindingKind::Warning => "warning",
                        FindingKind::Failure => "FAIL",
                    };
                    let bullet = if format == Format::Markdown { "- " } else { "" };
                    out.push_str(&format!("{bullet}{mark}: {}\n", f.message));
                }
            }
            out
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::fixtures::*;

    #[test]
    fn groups_thousands() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_000), "1,000");
        assert_eq!(thousands(1_234_567), "1,234,567");
        assert_eq!(thousands(-1_234), "-1,234");
    }

    #[test]
    fn table_shows_share_of_limit() {
        let r = report(vec![measurement("increment", 40_000_000, 5_000)]);
        let out = render(&r, &[], Format::Table);
        assert!(out.contains("increment"), "{out}");
        assert!(out.contains("40,000,000 (10%)"), "{out}");
        assert!(out.contains("5,000"), "{out}");
    }

    #[test]
    fn markdown_is_a_table() {
        let r = report(vec![measurement("a", 1, 1), measurement("b", 2, 2)]);
        let out = render(&r, &[], Format::Markdown);
        let lines: Vec<_> = out.lines().collect();
        assert!(lines[0].starts_with("| Call |"));
        assert!(lines[1].starts_with("|---|"));
        assert!(lines[2].starts_with("| a |"));
        assert!(lines[3].starts_with("| b |"));
    }

    #[test]
    fn markdown_escapes_pipes() {
        let r = report(vec![measurement("put | 4 KB", 1, 1)]);
        let out = render(&r, &[], Format::Markdown);
        assert!(out.contains("| put \\| 4 KB |"), "{out}");
        assert_eq!(markdown_cell("a\nb"), "a b");
    }

    #[test]
    fn errors_are_shown_in_place_of_numbers() {
        let mut m = measurement("boom", 1, 1);
        m.outcome = Outcome::Error {
            message: "Error(Contract, #1)".into(),
        };
        let out = render(&report(vec![m]), &[], Format::Table);
        assert!(out.contains("error: Error(Contract, #1)"), "{out}");
    }

    #[test]
    fn json_round_trips() {
        let r = report(vec![measurement("a", 1, 1)]);
        let out = render(&r, &[], Format::Json);
        assert_eq!(serde_json::from_str::<Report>(&out).unwrap(), r);
    }
}
