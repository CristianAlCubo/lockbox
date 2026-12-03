//! Estado y teclado.
use crate::store::{Entry, Store};
use crate::system;
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};
use zeroize::Zeroizing;

pub const TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Copy,
    Reveal,
    Edit,
    Delete,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum View {
    Mine,
    System,
    All,
}

pub enum Mode {
    List,
    Search,
    Password(Action, Zeroizing<String>),
    /// Campos: nombre, atributos, valor.
    New([Zeroizing<String>; 3], usize),
    Edit(Zeroizing<String>),
    ConfirmDelete,
}

pub struct App {
    pub store: Option<Store>,
    pub check: fn(&str) -> anyhow::Result<bool>,
    pub entries: Vec<Entry>,
    pub query: String,
    pub view: View,
    pub selected: usize,
    pub mode: Mode,
    pub revealed: Option<(Zeroizing<Vec<u8>>, Instant)>,
    pub clipboard: Option<(Zeroizing<Vec<u8>>, Instant)>,
    pub message: String,
    pub quit: bool,
}

pub fn parse_attributes(text: &str) -> Option<BTreeMap<String, String>> {
    text.split_whitespace()
        .map(|pair| {
            pair.split_once('=')
                .filter(|(k, v)| !k.is_empty() && !v.is_empty())
                .map(|(k, v)| (k.to_string(), v.to_string()))
        })
        .collect()
}

/// Reserva de antemano para que al crecer no queden copias sin borrar.
fn buffer() -> Zeroizing<String> {
    Zeroizing::new(String::with_capacity(4096))
}

fn type_into(field: &mut String, code: KeyCode) {
    match code {
        KeyCode::Char(c) => field.push(c),
        KeyCode::Backspace => {
            field.pop();
        }
        _ => {}
    }
}

impl App {
    pub fn new(store: Option<Store>) -> Self {
        let mut app = Self {
            store,
            check: system::check_password,
            entries: Vec::new(),
            query: String::new(),
            view: View::Mine,
            selected: 0,
            mode: Mode::List,
            revealed: None,
            clipboard: None,
            message: String::new(),
            quit: false,
        };
        app.reload();
        app
    }

    pub fn reload(&mut self) {
        if let Some(store) = &self.store {
            match store.list() {
                Ok(entries) => self.entries = entries,
                Err(e) => self.message = format!("Error: {e}"),
            }
        }
        self.selected = self.selected.min(self.visible().len().saturating_sub(1));
    }

    /// Secretos de la vista actual; con búsqueda, los mejores primero.
    pub fn visible(&self) -> Vec<&Entry> {
        let pattern = Pattern::parse(&self.query, CaseMatching::Ignore, Normalization::Smart);
        let mut matcher = Matcher::new(Config::DEFAULT);
        let mut buf = Vec::new();
        let mut found: Vec<(u32, &Entry)> = self
            .entries
            .iter()
            .filter(|e| match self.view {
                View::Mine => !e.is_system(),
                View::System => e.is_system(),
                View::All => true,
            })
            .filter_map(|e| {
                let mut text = format!("{} {}", e.label, e.collection);
                for (k, v) in e.attributes.iter().filter(|(k, _)| *k != "xdg:schema") {
                    text.push_str(&format!(" {k}={v}"));
                }
                let score = pattern.score(Utf32Str::new(&text, &mut buf), &mut matcher)?;
                Some((score, e))
            })
            .collect();
        found.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
        found.into_iter().map(|(_, e)| e).collect()
    }

    pub fn current(&self) -> Option<&Entry> {
        self.visible().get(self.selected).copied()
    }

    pub fn tick(&mut self) {
        if self
            .revealed
            .as_ref()
            .is_some_and(|(_, t)| t.elapsed() >= TIMEOUT)
        {
            self.revealed = None;
        }
        if self
            .clipboard
            .as_ref()
            .is_some_and(|(_, t)| t.elapsed() >= TIMEOUT)
        {
            self.clear_clipboard();
            self.message = "Portapapeles limpiado".into();
        }
    }

    pub fn clear_clipboard(&mut self) {
        if let Some((secret, _)) = self.clipboard.take() {
            system::clear_if_ours(&secret);
        }
    }

    fn next_view(&mut self) {
        self.view = match self.view {
            View::Mine => View::System,
            View::System => View::All,
            View::All => View::Mine,
        };
        self.selected = 0;
    }

    fn ask(&mut self, action: Action) {
        if let Some(entry) = self.current() {
            if entry.is_system() && matches!(action, Action::Edit | Action::Delete) {
                self.message = "Los secretos del sistema no se pueden editar ni borrar aquí".into();
                return;
            }
            self.message.clear();
            self.mode = Mode::Password(action, buffer());
        }
    }

    fn authorized(&mut self, action: Action) -> anyhow::Result<()> {
        match action {
            Action::Edit => self.mode = Mode::Edit(buffer()),
            Action::Delete => self.mode = Mode::ConfirmDelete,
            Action::Copy | Action::Reveal => {
                let (Some(path), Some(store)) =
                    (self.current().map(|e| e.path.clone()), &self.store)
                else {
                    return Ok(());
                };
                let secret = store.secret(&path)?;
                if action == Action::Copy {
                    system::copy(&secret)?;
                    self.clipboard = Some((secret, Instant::now()));
                    self.message.clear();
                } else {
                    self.revealed = Some((secret, Instant::now()));
                    self.message = "Pulsa cualquier tecla para ocultar".into();
                }
            }
        }
        Ok(())
    }

    pub fn key(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && key.code == KeyCode::Char('c') {
            self.quit = true;
            return;
        }
        if self.revealed.take().is_some() {
            self.message.clear();
            return;
        }
        // Una combinación con Ctrl no debe escribir en los campos.
        if ctrl {
            return;
        }
        if let Err(e) = self.handle(key.code) {
            self.mode = Mode::List;
            self.message = format!("Error: {e}");
        }
    }

    fn handle(&mut self, code: KeyCode) -> anyhow::Result<()> {
        let count = self.visible().len();
        let path = self.current().map(|e| e.path.clone());
        match std::mem::replace(&mut self.mode, Mode::List) {
            Mode::List => match code {
                KeyCode::Char('q') => self.quit = true,
                KeyCode::Down | KeyCode::Char('j') => {
                    self.selected = (self.selected + 1).min(count.saturating_sub(1))
                }
                KeyCode::Up | KeyCode::Char('k') => self.selected = self.selected.saturating_sub(1),
                KeyCode::Char('/') => self.mode = Mode::Search,
                KeyCode::Tab => self.next_view(),
                KeyCode::Esc => {
                    self.query.clear();
                    self.selected = 0;
                }
                KeyCode::Enter | KeyCode::Char('y' | 'c') => self.ask(Action::Copy),
                KeyCode::Char(' ' | 'v') => self.ask(Action::Reveal),
                KeyCode::Char('e') => self.ask(Action::Edit),
                KeyCode::Char('d') => self.ask(Action::Delete),
                KeyCode::Char('n') => self.mode = Mode::New([buffer(), buffer(), buffer()], 0),
                KeyCode::Char('r') => self.reload(),
                _ => {}
            },
            Mode::Search => match code {
                // Enter deja el filtro puesto y vuelve a la lista.
                KeyCode::Enter => {}
                KeyCode::Esc => {
                    self.query.clear();
                    self.selected = 0;
                }
                KeyCode::Down => {
                    self.selected = (self.selected + 1).min(count.saturating_sub(1));
                    self.mode = Mode::Search;
                }
                KeyCode::Up => {
                    self.selected = self.selected.saturating_sub(1);
                    self.mode = Mode::Search;
                }
                KeyCode::Tab => {
                    self.next_view();
                    self.mode = Mode::Search;
                }
                _ => {
                    type_into(&mut self.query, code);
                    self.selected = 0;
                    self.mode = Mode::Search;
                }
            },
            Mode::Password(action, mut password) => match code {
                KeyCode::Esc => {}
                KeyCode::Enter => {
                    if (self.check)(&password)? {
                        self.message.clear();
                        self.authorized(action)?;
                    } else {
                        std::thread::sleep(Duration::from_secs(if cfg!(test) { 0 } else { 2 }));
                        self.message = "✘ Contraseña incorrecta".into();
                        self.mode = Mode::Password(action, buffer());
                    }
                }
                _ => {
                    type_into(&mut password, code);
                    self.mode = Mode::Password(action, password);
                }
            },
            Mode::New(mut fields, mut at) => match code {
                KeyCode::Esc => {}
                KeyCode::Tab | KeyCode::Down => self.mode = Mode::New(fields, (at + 1) % 3),
                KeyCode::BackTab | KeyCode::Up => self.mode = Mode::New(fields, (at + 2) % 3),
                KeyCode::Enter if at < 2 => self.mode = Mode::New(fields, at + 1),
                KeyCode::Enter => match parse_attributes(&fields[1]) {
                    Some(attrs) if !fields[0].is_empty() && !fields[2].is_empty() => {
                        if let Some(store) = &self.store {
                            store.create(&fields[0], &attrs, &fields[2])?;
                            self.message = "✔ Secreto creado".into();
                            self.reload();
                        }
                    }
                    parsed => {
                        self.message =
                            "Faltan nombre o valor, o los atributos no son clave=valor".into();
                        at = if parsed.is_none() { 1 } else { 0 };
                        self.mode = Mode::New(fields, at);
                    }
                },
                _ => {
                    type_into(&mut fields[at], code);
                    self.mode = Mode::New(fields, at);
                }
            },
            Mode::Edit(mut value) => match code {
                KeyCode::Esc => {}
                KeyCode::Enter if !value.is_empty() => {
                    if let (Some(store), Some(path)) = (&self.store, path) {
                        store.set_secret(&path, &value)?;
                        self.message = "✔ Valor actualizado".into();
                        self.reload();
                    }
                }
                _ => {
                    type_into(&mut value, code);
                    self.mode = Mode::Edit(value);
                }
            },
            Mode::ConfirmDelete => {
                if code == KeyCode::Char('s')
                    && let (Some(store), Some(path)) = (&self.store, path)
                {
                    store.delete(&path)?;
                    self.message = "✔ Secreto borrado".into();
                    self.reload();
                }
            }
        }
        Ok(())
    }
}
