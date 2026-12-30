use std::io::{self, IsTerminal, Read, Write};
use std::path::Path;

use crate::app::{App, Key};
use crate::exporter::export_json;
use crate::scanner::{ScanOptions, scan};
use crate::units::escape_name;

const USAGE: &str = "Usage: trysac-disk-usage-tui <path> --export json [--si] \
(without --export, opens the terminal UI)";

/// Entry point for the command-line interface.
///
/// Returns the process exit code.
#[must_use]
pub fn run<I>(
    args: I,
    _stdin: impl Read,
    mut out: impl Write + IsTerminal,
    mut err: impl Write,
) -> i32
where
    I: IntoIterator<Item = String>,
{
    let args: Vec<String> = args.into_iter().collect();
    let is_tty = out.is_terminal();
    run_with_tty(&args, &mut out, is_tty, &mut err)
}

fn run_with_tty(args: &[String], out: &mut impl Write, is_tty: bool, err: &mut impl Write) -> i32 {
    if args.len() < 2 {
        let _ = writeln!(err, "{USAGE}");
        return 1;
    }
    let path = Path::new(&args[1]);
    let mut export = false;
    let mut export_format: Option<String> = None;
    let mut si = false;
    let mut index = 2;
    while index < args.len() {
        match args[index].as_str() {
            "--export" => {
                export = true;
                export_format = args.get(index + 1).cloned();
                index += 2;
            }
            "--si" => {
                si = true;
                index += 1;
            }
            other => {
                let _ = writeln!(err, "Unknown argument: {}", escape_name(other));
                return 1;
            }
        }
    }

    if export {
        if export_format.as_deref() != Some("json") {
            let _ = writeln!(err, "Only 'json' export format is supported.");
            return 1;
        }
        match scan(path, ScanOptions::default()) {
            Ok(tree) => {
                let mut writer = std::io::BufWriter::new(out);
                if let Err(error) = export_json(&tree, &mut writer, None) {
                    let _ = writeln!(err, "Export error: {error}");
                    return 1;
                }
                if let Err(error) = writer.flush() {
                    let _ = writeln!(err, "Flush error: {error}");
                    return 1;
                }
                0
            }
            Err(error) => {
                let _ = writeln!(err, "Scan error: {error}");
                1
            }
        }
    } else {
        if !is_tty {
            let _ = writeln!(
                err,
                "Error: standard output is not a terminal; \
                 use --export json for non-interactive output."
            );
            return 2;
        }
        match run_tui(path, si) {
            Ok(()) => 0,
            Err(error) => {
                let _ = writeln!(err, "TUI error: {error}");
                1
            }
        }
    }
}

fn run_tui(path: &Path, si: bool) -> io::Result<()> {
    use crossterm::{
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    };
    use ratatui::{Terminal, backend::CrosstermBackend};

    let mut app = build_app(path, si)?;
    enable_raw_mode()?;
    let mut screen = io::stdout();
    execute!(screen, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(screen);
    let mut terminal = Terminal::new(backend)?;

    let result = event_loop(&mut terminal, &mut app, read_key);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}

fn build_app(path: &Path, si: bool) -> io::Result<App> {
    let tree =
        scan(path, ScanOptions::default()).map_err(|e| io::Error::new(e.kind(), e.to_string()))?;
    let mut app = App::new(tree);
    app.set_si(si);
    Ok(app)
}

fn key_from_code(code: crossterm::event::KeyCode) -> Option<Key> {
    use crossterm::event::KeyCode;
    match code {
        KeyCode::Up => Some(Key::Up),
        KeyCode::Down => Some(Key::Down),
        KeyCode::Left => Some(Key::Left),
        KeyCode::Right => Some(Key::Right),
        KeyCode::Enter => Some(Key::Enter),
        KeyCode::Backspace => Some(Key::Backspace),
        KeyCode::Esc => Some(Key::Esc),
        KeyCode::Char(c) => Some(Key::Char(c)),
        _ => None,
    }
}

fn read_key() -> io::Result<Key> {
    use crossterm::event;
    loop {
        if let Some(key) = key_from_event(&event::read()?) {
            return Ok(key);
        }
    }
}

fn key_from_event(event: &crossterm::event::Event) -> Option<Key> {
    use crossterm::event::{Event, KeyEventKind};
    match event {
        // Windows also reports key releases; acting on them would run every command twice.
        Event::Key(key_event) if key_event.kind != KeyEventKind::Release => {
            key_from_code(key_event.code)
        }
        _ => None,
    }
}

fn event_loop<B: ratatui::backend::Backend>(
    terminal: &mut ratatui::Terminal<B>,
    app: &mut App,
    mut next_key: impl FnMut() -> io::Result<Key>,
) -> io::Result<()> {
    loop {
        terminal
            .draw(|frame| app.render(frame))
            .map_err(|err| io::Error::other(err.to_string()))?;
        let key = next_key()?;
        if app.update(key) {
            return Ok(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scanner::{Node, Tree};
    use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
    use ratatui::{Terminal, backend::TestBackend};
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::rc::Rc;
    use tempfile::TempDir;

    fn sample_tree() -> Tree {
        Tree {
            root: Node {
                name: "root".to_owned(),
                path: PathBuf::from("/root"),
                apparent_size: 30,
                file_count: 2,
                children: vec![
                    Node {
                        name: "a".to_owned(),
                        path: PathBuf::from("/root/a"),
                        apparent_size: 20,
                        file_count: 1,
                        children: Vec::new(),
                    },
                    Node {
                        name: "b".to_owned(),
                        path: PathBuf::from("/root/b"),
                        apparent_size: 10,
                        file_count: 1,
                        children: Vec::new(),
                    },
                ],
            },
            issues: Vec::new(),
        }
    }

    #[test]
    fn key_codes_map_to_app_keys() {
        assert_eq!(key_from_code(KeyCode::Up), Some(Key::Up));
        assert_eq!(key_from_code(KeyCode::Down), Some(Key::Down));
        assert_eq!(key_from_code(KeyCode::Left), Some(Key::Left));
        assert_eq!(key_from_code(KeyCode::Right), Some(Key::Right));
        assert_eq!(key_from_code(KeyCode::Enter), Some(Key::Enter));
        assert_eq!(key_from_code(KeyCode::Backspace), Some(Key::Backspace));
        assert_eq!(key_from_code(KeyCode::Esc), Some(Key::Esc));
        assert_eq!(key_from_code(KeyCode::Char('a')), Some(Key::Char('a')));
        assert_eq!(key_from_code(KeyCode::Tab), None);
        assert_eq!(key_from_code(KeyCode::Delete), None);
    }

    #[test]
    fn event_loop_renders_and_quits_on_q() {
        let mut app = App::new(sample_tree());
        let backend = TestBackend::new(40, 10);
        let mut terminal = Terminal::new(backend).unwrap();
        let mut keys = [Key::Down, Key::Up, Key::Char('s'), Key::Char('q')].into_iter();
        let result = event_loop(&mut terminal, &mut app, || {
            Ok::<Key, io::Error>(keys.next().unwrap_or(Key::Char('q')))
        });
        assert!(result.is_ok());
        assert!(app.sort_by_name());
    }

    #[derive(Clone, Default)]
    struct SharedBuffer(Rc<RefCell<Vec<u8>>>);

    impl SharedBuffer {
        fn text(&self) -> String {
            String::from_utf8_lossy(&self.0.borrow()).into_owned()
        }
    }

    impl io::Write for SharedBuffer {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(data);
            Ok(data.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum OutMode {
        Tty,
        Pipe,
        FailWrite,
        FailFlush,
    }

    struct FakeOut {
        buf: SharedBuffer,
        mode: OutMode,
    }

    impl FakeOut {
        fn new(mode: OutMode) -> Self {
            Self {
                buf: SharedBuffer::default(),
                mode,
            }
        }

        fn buffer(&self) -> SharedBuffer {
            self.buf.clone()
        }
    }

    impl io::Write for FakeOut {
        fn write(&mut self, data: &[u8]) -> io::Result<usize> {
            if self.mode == OutMode::FailWrite {
                return Err(io::Error::other("write failed"));
            }
            self.buf.write(data)
        }

        fn flush(&mut self) -> io::Result<()> {
            if self.mode == OutMode::FailFlush {
                return Err(io::Error::other("flush failed"));
            }
            self.buf.flush()
        }
    }

    fn to_args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| String::from(*item)).collect()
    }

    fn run_capture(items: &[&str], mode: OutMode) -> (i32, String, String) {
        let mut out = FakeOut::new(mode);
        let out_buf = out.buffer();
        let mut err = SharedBuffer::default();
        let err_buf = err.clone();
        let is_tty = mode == OutMode::Tty;
        let code = run_with_tty(&to_args(items), &mut out, is_tty, &mut err);
        (code, out_buf.text(), err_buf.text())
    }

    #[test]
    fn run_export_json_writes_tree() {
        let tmp = TempDir::new().unwrap();
        std::fs::write(tmp.path().join("file.txt"), b"hello").unwrap();
        let path = tmp.path().to_str().unwrap();
        let (code, out, err) = run_capture(&["prog", path, "--export", "json"], OutMode::Pipe);
        assert_eq!(code, 0);
        assert_eq!(err, "");
        let json: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(json["size"], 5);
    }

    #[test]
    fn run_si_flag_with_export() {
        let tmp = TempDir::new().unwrap();
        std::fs::write(tmp.path().join("blob.bin"), vec![0u8; 1500]).unwrap();
        let path = tmp.path().to_str().unwrap();
        let (code, out, err) =
            run_capture(&["prog", path, "--export", "json", "--si"], OutMode::Pipe);
        assert_eq!(code, 0);
        assert_eq!(err, "");
        assert!(out.contains("1500"));
    }

    #[test]
    fn run_escapes_unknown_argument() {
        let (code, _out, err) = run_capture(&["prog", ".", "--\x1b[2J"], OutMode::Pipe);
        assert_eq!(code, 1);
        assert!(!err.contains('\x1b'));
        assert!(err.contains("\\x1b[2J"));
    }

    #[test]
    fn run_export_handles_argument_and_scan_errors() {
        let tmp = TempDir::new().unwrap();
        let missing = tmp.path().join("missing");
        let missing = missing.to_str().unwrap();
        let (code, _out, err) = run_capture(&["prog", missing, "--export", "json"], OutMode::Pipe);
        assert_eq!(code, 1);
        assert!(err.contains("Scan error"));

        let (code, _out, err) = run_capture(&["prog"], OutMode::Pipe);
        assert_eq!(code, 1);
        assert!(err.contains("Usage:"));

        let path = tmp.path().to_str().unwrap();
        let (code, _out, err) = run_capture(&["prog", path, "--bogus"], OutMode::Pipe);
        assert_eq!(code, 1);
        assert!(err.contains("Unknown argument"));

        let (code, _out, err) = run_capture(&["prog", path, "--export", "xml"], OutMode::Pipe);
        assert_eq!(code, 1);
        assert!(err.contains("json"));

        let (code, _out, err) = run_capture(&["prog", path, "--export"], OutMode::Pipe);
        assert_eq!(code, 1);
        assert!(err.contains("json"));
    }

    #[test]
    fn run_export_reports_writer_and_flush_errors() {
        let tmp = TempDir::new().unwrap();
        std::fs::write(tmp.path().join("file.txt"), b"hello").unwrap();
        let path = tmp.path().to_str().unwrap();
        let (code, _out, err) =
            run_capture(&["prog", path, "--export", "json"], OutMode::FailFlush);
        assert_eq!(code, 1);
        assert!(err.contains("Flush error"));

        let big = TempDir::new().unwrap();
        for i in 0..300 {
            let dir = big.path().join(format!("child-{i}-{}", "x".repeat(80)));
            std::fs::create_dir(&dir).unwrap();
            std::fs::write(dir.join("f.bin"), b"x").unwrap();
        }
        let big_path = big.path().to_str().unwrap();
        let (code, _out, err) =
            run_capture(&["prog", big_path, "--export", "json"], OutMode::FailWrite);
        assert_eq!(code, 1);
        assert!(err.contains("Export error"));
    }

    #[test]
    fn run_without_export_and_not_tty_returns_2() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().to_str().unwrap();
        let (code, _out, err) = run_capture(&["prog", path], OutMode::Pipe);
        assert_eq!(code, 2);
        assert!(err.contains("not a terminal"));
    }

    #[test]
    fn run_in_tty_mode_reports_scan_error() {
        let tmp = TempDir::new().unwrap();
        let missing = tmp.path().join("missing");
        let missing = missing.to_str().unwrap();
        let (code, _out, err) = run_capture(&["prog", missing], OutMode::Tty);
        assert_eq!(code, 1);
        assert!(err.contains("TUI error"));
    }

    #[test]
    fn build_app_scans_directory_and_reports_missing_path() {
        let tmp = TempDir::new().unwrap();
        std::fs::write(tmp.path().join("a.txt"), b"abc").unwrap();
        let app = build_app(tmp.path(), true).unwrap();
        assert_eq!(app.current_node().apparent_size, 3);
        assert!(build_app(&tmp.path().join("missing"), false).is_err());
    }

    #[test]
    fn key_from_event_maps_keys_and_ignores_other_events() {
        let key_event = Event::Key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));
        assert_eq!(key_from_event(&key_event), Some(Key::Char('x')));
        let release = Event::Key(KeyEvent::new_with_kind(
            KeyCode::Char('x'),
            KeyModifiers::NONE,
            KeyEventKind::Release,
        ));
        assert_eq!(key_from_event(&release), None);
        let resize = Event::Resize(10, 10);
        assert_eq!(key_from_event(&resize), None);
    }

    #[test]
    fn event_loop_propagates_key_error() {
        let mut app = App::new(sample_tree());
        let backend = TestBackend::new(40, 10);
        let mut terminal = Terminal::new(backend).unwrap();
        let result = event_loop(&mut terminal, &mut app, || {
            Err::<Key, io::Error>(io::Error::other("read failed"))
        });
        assert!(result.is_err());
    }
}
