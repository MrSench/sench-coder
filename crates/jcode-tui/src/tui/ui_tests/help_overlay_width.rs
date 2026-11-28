use super::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;

/// Render the `/help` overlay at the given terminal size and return each row's
/// text exactly as the terminal would show it (trailing blanks trimmed).
fn render_help_rows(width: u16, height: u16) -> Vec<String> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("test terminal");
    let state = TestState {
        help_scroll: Some(0),
        ..Default::default()
    };
    terminal
        .draw(|frame| {
            let area = Rect::new(0, 0, width, height);
            crate::tui::ui::overlays::draw_help_overlay(frame, area, 0, &state);
        })
        .expect("draw help overlay");

    let buf = terminal.backend().buffer();
    (0..height)
        .map(|y| {
            (0..width)
                .map(|x| buf[(x, y)].symbol())
                .collect::<String>()
                .trim_end()
                .to_string()
        })
        .collect()
}

/// Content columns of an interior overlay row (between the two borders).
fn inner_text(row: &str) -> Option<&str> {
    let body = row.strip_prefix('│')?;
    let body = body.strip_suffix('│')?;
    Some(body)
}

fn find_row<'a>(rows: &'a [String], needle: &str) -> &'a str {
    rows.iter()
        .find(|row| row.contains(needle))
        .unwrap_or_else(|| panic!("missing {needle} row"))
}

#[test]
fn help_overlay_rows_stay_one_row_per_command_at_narrow_widths() {
    for width in [80u16, 60u16, 40u16] {
        let rows = render_help_rows(width, 60);
        for row in &rows {
            let Some(body) = inner_text(row) else {
                continue;
            };
            // A wrapped continuation would start flush against the border.
            // Every real help row is a section header ("  Commands"), an entry
            // ("    /cmd  description"), or blank.
            assert!(
                body.trim().is_empty() || body.starts_with("  "),
                "row wrapped at width {width}: {row:?}"
            );
        }
    }
}

#[test]
fn help_overlay_clips_long_rows_with_an_ellipsis() {
    // Tall enough that every section is rendered, so entries far down the list
    // are covered too.
    let wide = render_help_rows(80, 200);
    let provider = find_row(&wide, "/provider-test-coverage");
    let body = inner_text(provider).expect("interior row");
    assert!(body.ends_with('…'), "clipped at 80 columns: {provider:?}");
    assert_eq!(unicode_width::UnicodeWidthStr::width(body), 78);

    let skills = find_row(&wide, "/skills");
    let body = inner_text(skills).expect("interior row");
    assert!(
        !body.ends_with('…') && body.contains("Sench Coder-endorsed recommendations"),
        "the renamed /skills entry still fits at 80 columns: {skills:?}"
    );

    let narrow = render_help_rows(60, 200);
    for needle in [
        "/provider-test-coverage",
        "/skills",
        "/transfer",
        "/test [claim]",
        "/triage",
    ] {
        let row = find_row(&narrow, needle);
        let body = inner_text(row).expect("interior row");
        assert!(
            body.ends_with('…'),
            "{needle} should be clipped with an ellipsis at 60 columns: {row:?}"
        );
        assert_eq!(
            unicode_width::UnicodeWidthStr::width(body),
            58,
            "{needle} should fill the 58-cell content width: {row:?}"
        );
    }

    // Short rows keep their full text and gain no spurious ellipsis.
    let quit = find_row(&narrow, "/quit  Exit Sench Coder");
    assert!(!inner_text(quit).expect("interior row").ends_with('…'));
}
