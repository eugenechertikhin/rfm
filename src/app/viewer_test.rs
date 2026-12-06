//! Юнит-тесты встроенного просмотрщика

use super::*;
use std::path::PathBuf;

/// Приложение с просмотрщиком файла во временной директории.
fn app_with_viewer() -> (App, PathBuf) {
    let dir = std::env::temp_dir().join(format!("rfm_viewer_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("f.txt");
    std::fs::write(&path, "hello\n").unwrap();
    let mut app = App::new(crate::config::Config::default());
    app.open_viewer(&path);
    assert!(app.active_panel().viewer.is_some());
    (app, dir)
}

fn chord(app: &mut App, c: char) {
    app.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL));
    app.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
}

#[test]
fn ctrl_x_h_opens_viewer_help() {
    let (mut app, dir) = app_with_viewer();
    chord(&mut app, 'h');
    let help = app.help.as_ref().expect("help open");
    assert_eq!(help.name, "Viewer help");
    let text: Vec<String> = help.content_lines().cloned().unwrap_or_default();
    assert!(text.iter().any(|l| l.contains("toggle hex dump")));
    assert!(text.iter().any(|l| l.contains("start search")));
    assert!(!text.iter().any(|l| l.contains("Panels:"))); // не общий help

    // Закрытие помощи возвращает в просмотрщик.
    app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));
    assert!(app.help.is_none());
    assert!(app.active_panel().viewer.is_some());
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn ctrl_x_h_outside_viewer_opens_general_help() {
    let mut app = App::new(crate::config::Config::default());
    chord(&mut app, 'h');
    let help = app.help.as_ref().expect("help open");
    assert_eq!(help.name, "Help");
    let text: Vec<String> = help.content_lines().cloned().unwrap_or_default();
    assert!(text.iter().any(|l| l.contains("Panels:")));
}

#[test]
fn sanitize_line_expands_tab_to_width() {
    assert_eq!(sanitize_line("a\tb", 1), "a b");
    assert_eq!(sanitize_line("a\tb", 2), "a  b");
    assert_eq!(sanitize_line("\t\t", 3), "      ");
    assert_eq!(sanitize_line("a\x07b", 8), "a.b"); // прочие управляющие — `.`
}

/// Просмотрщик над файлом с табами (через `open_viewer`, ширина — из конфига).
fn viewer_on(content: &str, tab_width: usize, tag: &str) -> (App, PathBuf) {
    let dir = std::env::temp_dir().join(format!("rfm_viewer_tab_{}_{}", std::process::id(), tag));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("t.txt");
    std::fs::write(&path, content).unwrap();
    let mut cfg = crate::config::Config::default();
    cfg.tab_width = tab_width;
    let mut app = App::new(cfg);
    app.open_viewer(&path);
    (app, dir)
}

#[test]
fn viewer_shows_tab_as_configured_spaces() {
    let (mut app, dir) = viewer_on("a\tb\n", 2, "show");
    let v = app.active_panel_mut().viewer.as_mut().unwrap();
    assert_eq!(v.window(0, 1), vec!["a  b".to_string()]);
    // Смена ширины на лету — текст перечитывается с новой шириной.
    v.set_tab_width(6);
    assert_eq!(v.window(0, 1), vec!["a      b".to_string()]);
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn viewer_search_columns_follow_tab_width_and_reset_on_change() {
    let (mut app, dir) = viewer_on("\tneedle\n", 8, "find");
    app.handle_key(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE));
    for c in "needle".chars() {
        app.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
    }
    app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
    let v = app.active_panel_mut().viewer.as_mut().unwrap();
    // Совпадение — после 8 пробелов таба: подсветка совпадает с показанным текстом.
    assert_eq!(v.find.as_ref().unwrap().matches, vec![(0, 8)]);
    // Ширина поменялась — старые колонки неверны, совпадения сбрасываются.
    v.set_tab_width(2);
    assert!(v.find.is_none());
    std::fs::remove_dir_all(&dir).ok();
}
