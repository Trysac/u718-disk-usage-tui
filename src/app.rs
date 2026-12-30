use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::{Modifier, Style},
    text::Span,
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

use crate::{
    scanner::{Node, Tree},
    units::{escape_name, format_size},
};

/// Key events handled by the application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    /// Move the selection up.
    Up,
    /// Move the selection down.
    Down,
    /// Move left.
    Left,
    /// Move right.
    Right,
    /// Open the selected folder or confirm the filter.
    Enter,
    /// Go up to the parent folder or delete the last filter character.
    Backspace,
    /// Cancel filter mode.
    Esc,
    /// Type a character.
    Char(char),
}

/// The terminal application state.
pub struct App {
    root: Tree,
    current_path: Vec<usize>,
    children: Vec<Node>,
    filter_mode: bool,
    filter: String,
    sort_by_name: bool,
    si: bool,
    selected: usize,
}

impl App {
    /// Creates a new app from a scanned tree.
    #[must_use]
    pub fn new(tree: Tree) -> Self {
        let mut app = Self {
            root: tree,
            current_path: Vec::new(),
            children: Vec::new(),
            filter_mode: false,
            filter: String::new(),
            sort_by_name: false,
            si: false,
            selected: 0,
        };
        app.refresh_children();
        app
    }

    /// Selects SI units (powers of 1000) or binary units (powers of 1024) for sizes.
    pub fn set_si(&mut self, si: bool) {
        self.si = si;
    }

    /// Returns the current directory node being displayed.
    #[must_use]
    pub fn current_node(&self) -> &Node {
        let mut node = &self.root.root;
        for &idx in &self.current_path {
            node = &node.children[idx];
        }
        node
    }

    /// Returns the visible children of the current directory.
    #[must_use]
    pub fn children(&self) -> &[Node] {
        &self.children
    }

    /// Returns the index of the selected child.
    #[must_use]
    pub fn selected_index(&self) -> usize {
        self.selected
    }

    /// Returns the current filter text.
    #[must_use]
    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// Returns true if filter mode is active.
    #[must_use]
    pub fn is_filter_mode(&self) -> bool {
        self.filter_mode
    }

    /// Returns true if sorting by name (otherwise by size).
    #[must_use]
    pub fn sort_by_name(&self) -> bool {
        self.sort_by_name
    }

    /// Processes a key event, updating the state. Returns true if the application should quit.
    #[must_use]
    pub fn update(&mut self, key: Key) -> bool {
        if self.filter_mode {
            match key {
                Key::Char(c) => {
                    self.filter.push(c);
                    self.refresh_children();
                }
                Key::Backspace => {
                    self.filter.pop();
                    self.refresh_children();
                }
                Key::Enter => {
                    self.filter_mode = false;
                    self.refresh_children();
                }
                Key::Esc => {
                    self.filter.clear();
                    self.filter_mode = false;
                    self.refresh_children();
                }
                _ => {}
            }
            return false;
        }

        match key {
            Key::Up => {
                if self.selected > 0 {
                    self.selected -= 1;
                }
            }
            Key::Down => {
                if self.selected + 1 < self.children.len() {
                    self.selected += 1;
                }
            }
            Key::Enter => {
                if let Some(needle) = self.children.get(self.selected).map(|c| c.path.clone())
                    && let Some(index) = self
                        .current_node()
                        .children
                        .iter()
                        .position(|child| child.path == needle)
                {
                    self.current_path.push(index);
                    self.selected = 0;
                    self.refresh_children();
                }
            }
            Key::Backspace => {
                if !self.current_path.is_empty() {
                    let left = self.current_node().path.clone();
                    self.current_path.pop();
                    self.refresh_children();
                    self.selected = self
                        .children
                        .iter()
                        .position(|child| child.path == left)
                        .unwrap_or(0);
                }
            }
            Key::Char('s') => {
                self.sort_by_name = !self.sort_by_name;
                self.refresh_children();
            }
            Key::Char('/') => {
                self.filter.clear();
                self.filter_mode = true;
                self.refresh_children();
            }
            Key::Char('q') => {
                return true;
            }
            _ => {}
        }
        false
    }

    /// Renders the UI into a ratatui frame.
    pub fn render(&self, frame: &mut Frame) {
        let area = frame.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(1),
                Constraint::Min(0),
                Constraint::Length(1),
            ])
            .split(area);

        let current_path = escape_name(self.current_node().path.to_string_lossy().as_ref());
        let sort_label = if self.sort_by_name {
            "by name"
        } else {
            "by size"
        };
        let filter_suffix = if self.filter.is_empty() {
            String::new()
        } else {
            format!(" filter: {}", escape_name(&self.filter))
        };
        let header_line = format!("Path: {current_path} | Sort: {sort_label}{filter_suffix}");
        frame.render_widget(Paragraph::new(header_line), chunks[0]);

        let items: Vec<ListItem> = self
            .children
            .iter()
            .map(|child| {
                let entry_name = escape_name(&child.name);
                let size_col = format_size(child.apparent_size, self.si);
                let count_col = format!("{} files", child.file_count);
                let row_text = format!("{entry_name:<40} {size_col:>10} {count_col:>10}");
                ListItem::new(Span::raw(row_text))
            })
            .collect();

        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL))
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED));
        let mut list_state = ListState::default();
        list_state.select(Some(self.selected));
        frame.render_stateful_widget(list, chunks[1], &mut list_state);

        let hint_line = if self.children.is_empty() {
            "no matches"
        } else {
            "Enter: open  Backspace: up  s: sort  /: filter  q: quit"
        };
        frame.render_widget(Paragraph::new(hint_line), chunks[2]);
    }

    fn refresh_children(&mut self) {
        let current = self.current_node().clone();
        let mut children = current.children;
        if !self.filter.is_empty() {
            let needle = self.filter.to_lowercase();
            children.retain(|child| child.name.to_lowercase().contains(&needle));
        }
        if self.sort_by_name {
            children.sort_by(|a, b| a.name.cmp(&b.name));
        } else {
            children.sort_by(|a, b| {
                b.apparent_size
                    .cmp(&a.apparent_size)
                    .then_with(|| a.name.cmp(&b.name))
            });
        }
        self.children = children;
        if self.selected >= self.children.len() {
            self.selected = self.children.len().saturating_sub(1);
        }
        if self.children.is_empty() {
            self.selected = 0;
        }
    }
}
