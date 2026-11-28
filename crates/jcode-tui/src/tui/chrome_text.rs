//! Helpers for keeping single-row UI chrome inside its terminal width.
//!
//! Chrome rows (help lists, command palette rows, status lines) must never
//! wrap. When a row is too wide for the space available it is clipped and ends
//! with an ellipsis, measured in Unicode display cells rather than characters.

use ratatui::text::{Line, Span};

/// Clip `line` to at most `max_cells` terminal cells.
///
/// Returns the line unchanged when it already fits. Otherwise keeps whole
/// glyphs up to `max_cells - 1` cells and appends `…` in the style of the text
/// it replaced, so one logical row stays one visual row.
pub(crate) fn clip_line_to_cells(line: Line<'static>, max_cells: usize) -> Line<'static> {
    if max_cells == 0 {
        return Line::from("");
    }
    if line.width() <= max_cells {
        return line;
    }

    let budget = max_cells.saturating_sub(1);
    let mut used = 0usize;
    let mut spans: Vec<Span<'static>> = Vec::new();
    for span in line.spans {
        let mut kept = String::new();
        let mut cut = false;
        for ch in span.content.chars() {
            let width = unicode_width::UnicodeWidthChar::width(ch).unwrap_or(0);
            if used + width > budget {
                cut = true;
                break;
            }
            used += width;
            kept.push(ch);
        }
        if !kept.is_empty() {
            spans.push(Span::styled(kept, span.style));
        }
        if cut {
            spans.push(Span::styled("…", span.style));
            break;
        }
    }
    Line::from(spans).style(line.style)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::style::{Color, Style};

    fn text(line: &Line<'static>) -> String {
        line.spans.iter().map(|span| span.content.as_ref()).collect()
    }

    #[test]
    fn lines_that_fit_are_left_untouched() {
        let line = Line::from(Span::styled("    /help  Show this help overlay", Style::default()));
        let clipped = clip_line_to_cells(line.clone(), 60);
        assert_eq!(text(&clipped), text(&line));
        assert!(!text(&clipped).ends_with('…'));
    }

    #[test]
    fn long_lines_are_cut_to_the_width_with_an_ellipsis() {
        let line = Line::from(vec![
            Span::styled("    /skills  ", Style::default()),
            Span::styled("Show loaded skills and Sench Coder-endorsed recommendations", Style::default().fg(Color::Gray)),
        ]);
        let clipped = clip_line_to_cells(line, 40);
        assert_eq!(clipped.width(), 40);
        assert_eq!(text(&clipped), "    /skills  Show loaded skills and Sen…");
    }

    #[test]
    fn wide_glyphs_are_measured_in_display_cells() {
        let line = Line::from(Span::styled("日本語のテキストです", Style::default()));
        let clipped = clip_line_to_cells(line, 8);
        assert_eq!(clipped.width(), 7);
        assert_eq!(text(&clipped), "日本語…");
    }

    #[test]
    fn zero_width_returns_an_empty_row() {
        let line = Line::from("anything");
        assert_eq!(text(&clip_line_to_cells(line, 0)), "");
    }
}
