//! Рендер встроенного редактора.

use super::*;
use crate::app::{disp_width, Editor};
use ratatui::text::{Line, Span};

/// Экранный вид символа: таб — `tab_width` пробелов, прочие управляющие — `.`.
fn cell_text(c: char, tab_width: usize) -> String {
    if c == '\t' {
        " ".repeat(tab_width)
    } else if c.is_control() {
        ".".to_string()
    } else {
        c.to_string()
    }
}

/// Рисует встроенный редактор файла в области панели. Курсор — ячейка со стилем
/// курсора темы (терминальный курсор в TUI скрыт).
pub(super) fn render_editor(f: &mut Frame, area: Rect, ed: &mut Editor, theme: &Theme, active: bool) {
    let base = Style::default().bg(theme.bg).fg(theme.fg);
    let border_style = if active {
        Style::default().bg(theme.bg).fg(theme.fg).add_modifier(Modifier::BOLD)
    } else {
        Style::default().bg(theme.bg).fg(Color::DarkGray)
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(format!("Edit: {}{}", ed.name, if ed.dirty { " *" } else { "" }))
        .style(base);
    let inner = block.inner(area);
    f.render_widget(block, area);
    ed.page = inner.height as usize;
    ed.cols = inner.width as usize;
    // Курсор мог оказаться вне окна (первый рендер, resize) — подгоняем прокрутку.
    ed.ensure_visible(ed.page, ed.cols);

    let cur_style = Style::default().bg(theme.cursor_bg).fg(theme.cursor_fg);
    // Выделенные строки (Shift+↑/↓) — фоном выделения темы.
    let sel = ed.sel_range();
    let sel_style = Style::default().bg(theme.select_bg).fg(theme.select_fg);
    for row in 0..inner.height {
        let li = ed.voff + row as usize;
        if li >= ed.lines.len() {
            break;
        }
        let base = if sel.is_some_and(|(a, b)| (a..=b).contains(&li)) { sel_style } else { base };
        let rect = Rect::new(inner.x, inner.y + row, inner.width, 1);
        let tw = ed.tab_width;
        let chars: Vec<char> = ed.lines[li].chars().skip(ed.hoff).collect();
        let text = |cs: &[char]| -> String { cs.iter().map(|&c| cell_text(c, tw)).collect() };
        let line = if active && li == ed.cur_line {
            // Строка с курсором: до курсора / ячейка курсора / после. Курсор на табе —
            // на первой из его ячеек, остальные ячейки таба — обычным фоном.
            let col = ed.cur_col - ed.hoff; // ensure_visible гарантирует cur_col >= hoff
            let pre = text(&chars[..col.min(chars.len())]);
            let (cur, tail) = match chars.get(col) {
                Some(&c) if c == '\t' => (" ".to_string(), " ".repeat(disp_width(c, tw).saturating_sub(1))),
                Some(&c) => (cell_text(c, tw), String::new()),
                None => (" ".to_string(), String::new()),
            };
            let post = format!("{tail}{}", text(chars.get(col + 1..).unwrap_or(&[])));
            Line::from(vec![
                Span::styled(pre, base),
                Span::styled(cur, cur_style),
                Span::styled(post, base),
            ])
        } else {
            Line::from(Span::styled(text(&chars), base))
        };
        f.render_widget(Paragraph::new(line).style(base), rect);
    }
}
