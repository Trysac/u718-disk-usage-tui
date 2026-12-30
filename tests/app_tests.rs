use disk_usage_tui::{App, Key, Node, Tree};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use std::path::PathBuf;

fn make_tree() -> Tree {
    let root = Node {
        name: "root".to_owned(),
        path: PathBuf::from("/root"),
        apparent_size: 100,
        file_count: 10,
        children: vec![
            Node {
                name: "sub1".to_owned(),
                path: PathBuf::from("/root/sub1"),
                apparent_size: 60,
                file_count: 5,
                children: vec![],
            },
            Node {
                name: "sub2".to_owned(),
                path: PathBuf::from("/root/sub2"),
                apparent_size: 40,
                file_count: 5,
                children: vec![],
            },
        ],
    };
    Tree {
        root,
        issues: vec![],
    }
}

#[test]
fn update_enter_backspace_sort_filter_quit() {
    let tree = make_tree();
    let mut app = App::new(tree);
    assert_eq!(app.children().len(), 2);
    assert_eq!(app.selected_index(), 0);

    // Enter into sub1
    assert!(!app.update(Key::Enter));
    assert_eq!(app.current_node().name, "sub1");
    assert_eq!(app.children(), []);
    assert!(!app.update(Key::Backspace));
    assert_eq!(app.current_node().name, "root");
    assert_eq!(app.selected_index(), 0); // sub1 was at index 0

    // Sort by name: should swap sub1 and sub2
    assert!(!app.update(Key::Char('s')));
    assert!(app.sort_by_name());
    assert_eq!(app.children()[0].name, "sub1"); // sub1 < sub2 alphabetically
    assert_eq!(app.children()[1].name, "sub2");

    // Filter: press '/', type 'sub2', enter
    assert!(!app.update(Key::Char('/')));
    assert!(app.is_filter_mode());
    for c in "sub2".chars() {
        assert!(!app.update(Key::Char(c)));
    }
    assert!(!app.update(Key::Enter));
    assert!(!app.is_filter_mode());
    assert_eq!(app.children().len(), 1);
    assert_eq!(app.children()[0].name, "sub2");

    // Filter with no matches
    assert!(!app.update(Key::Char('/')));
    for c in "nomatch".chars() {
        assert!(!app.update(Key::Char(c)));
    }
    assert!(!app.update(Key::Enter));
    assert_eq!(app.children(), []);

    // Quit
    assert!(app.update(Key::Char('q')));
}

#[test]
fn render_at_80x24_contains_expected_output() {
    let tree = make_tree();
    let app = App::new(tree);
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| app.render(frame)).unwrap();
    let buffer = terminal.backend().buffer();
    let output = buffer_to_string(buffer, 80);

    assert!(output.contains("Path: /root"));
    assert!(output.contains("Sort: by size"));
    assert!(output.contains("sub1"));
    assert!(output.contains("60 B"));
    assert!(output.contains("5 files"));
    assert!(output.contains("sub2"));
    assert!(output.contains("40 B"));
    assert!(output.contains("Enter: open  Backspace: up  s: sort  /: filter  q: quit"));
}

#[test]
fn render_at_20x5_does_not_panic() {
    let tree = make_tree();
    let app = App::new(tree);
    let backend = TestBackend::new(20, 5);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| app.render(frame)).unwrap();
    let buffer = terminal.backend().buffer();
    let output = buffer_to_string(buffer, 20);
    assert_ne!(output, "");
}

#[test]
fn render_escapes_control_characters() {
    let evil_name = "\x1b[2Jevil";
    let tree = Tree {
        root: Node {
            name: "root".to_owned(),
            path: PathBuf::from("/root"),
            apparent_size: 0,
            file_count: 0,
            children: vec![Node {
                name: evil_name.to_owned(),
                path: PathBuf::from("/root/evil"),
                apparent_size: 10,
                file_count: 1,
                children: vec![],
            }],
        },
        issues: vec![],
    };
    let app = App::new(tree);
    let backend = TestBackend::new(80, 24);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| app.render(frame)).unwrap();
    let buffer = terminal.backend().buffer();
    let output = buffer_to_string(buffer, 80);
    assert!(!output.contains('\x1b'));
    assert!(output.contains("\\x1b[2Jevil"));
}

fn make_sortable_tree() -> Tree {
    Tree {
        root: Node {
            name: "root".to_owned(),
            path: PathBuf::from("/root"),
            apparent_size: 110,
            file_count: 2,
            children: vec![
                Node {
                    name: "zeta".to_owned(),
                    path: PathBuf::from("/root/zeta"),
                    apparent_size: 100,
                    file_count: 1,
                    children: vec![],
                },
                Node {
                    name: "alpha".to_owned(),
                    path: PathBuf::from("/root/alpha"),
                    apparent_size: 10,
                    file_count: 1,
                    children: vec![],
                },
            ],
        },
        issues: vec![],
    }
}

#[test]
fn navigation_tracks_node_identity_when_sorted_by_name() {
    let mut app = App::new(make_sortable_tree());
    // Default size order: zeta (100) before alpha (10).
    assert_eq!(app.children()[0].name, "zeta");
    assert!(!app.update(Key::Char('s')));
    assert_eq!(app.children()[0].name, "alpha");
    assert_eq!(app.children()[1].name, "zeta");
    assert!(!app.update(Key::Down));
    assert_eq!(app.selected_index(), 1);
    assert!(!app.update(Key::Enter));
    assert_eq!(app.current_node().name, "zeta");
    assert!(!app.update(Key::Backspace));
    assert_eq!(app.current_node().name, "root");
    assert_eq!(app.children()[app.selected_index()].name, "zeta");
}

#[test]
fn navigation_tracks_node_identity_with_filter() {
    let mut app = App::new(make_tree());
    assert!(!app.update(Key::Char('/')));
    for c in "sub2".chars() {
        assert!(!app.update(Key::Char(c)));
    }
    assert!(!app.update(Key::Enter));
    assert_eq!(app.children().len(), 1);
    assert_eq!(app.children()[0].name, "sub2");
    assert!(!app.update(Key::Enter));
    assert_eq!(app.current_node().name, "sub2");
    assert!(!app.update(Key::Backspace));
    assert_eq!(app.current_node().name, "root");
    assert_eq!(app.children()[app.selected_index()].name, "sub2");
}

#[test]
fn render_escapes_control_characters_in_header_and_filter() {
    let evil = "\x1b[2Jevil";
    let tree = Tree {
        root: Node {
            name: evil.to_owned(),
            path: PathBuf::from(format!("/root/{evil}")),
            apparent_size: 0,
            file_count: 0,
            children: vec![],
        },
        issues: vec![],
    };
    let app = App::new(tree);
    let output = render_to_string(&app, 80, 24);
    assert!(!output.contains('\x1b'));
    assert!(output.contains("Path: /root/\\x1b[2Jevil"));

    let mut filtered = App::new(make_tree());
    assert!(!filtered.update(Key::Char('/')));
    for c in "\x1b[2J".chars() {
        assert!(!filtered.update(Key::Char(c)));
    }
    let output = render_to_string(&filtered, 80, 24);
    assert!(!output.contains('\x1b'));
    assert!(output.contains("filter: \\x1b[2J"));
}

#[test]
fn navigation_keys_and_filter_editing() {
    let mut app = App::new(make_tree());

    // Up at the top and Down at the bottom are clamped.
    assert!(!app.update(Key::Up));
    assert_eq!(app.selected_index(), 0);
    assert!(!app.update(Key::Down));
    assert_eq!(app.selected_index(), 1);
    assert!(!app.update(Key::Down));
    assert_eq!(app.selected_index(), 1);
    assert!(!app.update(Key::Up));
    assert_eq!(app.selected_index(), 0);

    // Keys that do not apply at the root are ignored.
    assert!(!app.update(Key::Backspace));
    assert_eq!(app.current_node().name, "root");
    assert!(!app.update(Key::Left));
    assert!(!app.update(Key::Right));
    assert!(!app.update(Key::Char('x')));

    // Filter typing, backspace and escape in filter mode.
    assert!(!app.update(Key::Char('/')));
    // Navigation keys are ignored while typing a filter.
    assert!(!app.update(Key::Up));
    assert!(!app.update(Key::Left));
    assert_eq!(app.filter(), "");
    assert!(!app.update(Key::Char('s')));
    assert_eq!(app.filter(), "s");
    assert!(!app.update(Key::Backspace));
    assert_eq!(app.filter(), "");
    assert!(!app.update(Key::Char('u')));
    assert_eq!(app.filter(), "u");
    assert!(!app.update(Key::Esc));
    assert!(!app.is_filter_mode());
    assert_eq!(app.filter(), "");
    assert_eq!(app.children().len(), 2);

    // Enter on a folder without children stays there; Backspace selects it again.
    assert!(!app.update(Key::Enter));
    assert_eq!(app.current_node().name, "sub1");
    assert_eq!(app.current_node().path, PathBuf::from("/root/sub1"));
    assert!(!app.update(Key::Enter));
    assert_eq!(app.current_node().name, "sub1");
    assert!(!app.update(Key::Backspace));
    assert_eq!(app.current_node().name, "root");
    assert_eq!(app.selected_index(), 0);
}

#[test]
fn render_shows_sort_filter_and_no_matches() {
    let mut app = App::new(make_tree());
    app.set_si(true);
    assert!(!app.update(Key::Char('s')));
    assert!(!app.update(Key::Char('/')));
    for c in "sub".chars() {
        assert!(!app.update(Key::Char(c)));
    }
    assert!(!app.update(Key::Enter));
    let output = render_to_string(&app, 80, 24);
    assert!(output.contains("Sort: by name"));
    assert!(output.contains("filter: sub"));
    assert!(output.contains("sub1"));

    assert!(!app.update(Key::Char('/')));
    for c in "zzz".chars() {
        assert!(!app.update(Key::Char(c)));
    }
    assert!(!app.update(Key::Enter));
    assert_eq!(app.children(), []);
    let output = render_to_string(&app, 80, 24);
    assert!(output.contains("no matches"));
}

fn render_to_string(app: &App, width: u16, height: u16) -> String {
    let backend = TestBackend::new(width, height);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|frame| app.render(frame)).unwrap();
    buffer_to_string(terminal.backend().buffer(), width)
}

// Helper to convert ratatui buffer to String
fn buffer_to_string(buffer: &ratatui::buffer::Buffer, width: u16) -> String {
    let width = usize::from(width);
    let mut s = String::new();
    for (i, cell) in buffer.content().iter().enumerate() {
        s.push(cell.symbol().chars().next().unwrap_or(' '));
        if (i + 1) % width == 0 {
            s.push('\n');
        }
    }
    s
}
