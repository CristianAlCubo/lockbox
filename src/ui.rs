//! Dibujo de la interfaz.
use crate::app::{Action, App, Mode, TIMEOUT, View};
use crate::store::URL_KEY;
use crate::system;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, List, ListState, Paragraph, Wrap};

fn block(title: &str) -> Block<'_> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .title(format!(" {title} "))
}

fn dots(text: &str) -> String {
    "•".repeat(text.chars().count())
}

fn popup(frame: &mut Frame, title: &str, lines: Vec<Line>) {
    let area = frame.area();
    let width = area.width.min(64);
    let height = area.height.min(lines.len() as u16 + 2);
    let rect = Rect::new(
        (area.width - width) / 2,
        (area.height - height) / 2,
        width,
        height,
    );
    frame.render_widget(Clear, rect);
    let style = Style::new().fg(Color::Yellow);
    frame.render_widget(
        Paragraph::new(lines).block(block(title).border_style(style)),
        rect,
    );
}

pub fn draw(frame: &mut Frame, app: &App) {
    let [top, body, status, help] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(3),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());
    let [left, right] =
        Layout::horizontal([Constraint::Percentage(45), Constraint::Percentage(55)]).areas(body);

    let cursor = if matches!(app.mode, Mode::Search) {
        "▏"
    } else {
        ""
    };
    frame.render_widget(
        Paragraph::new(format!("{}{cursor}", app.query)).block(block("Buscar  /")),
        top,
    );

    let visible = app.visible();
    let view = match app.view {
        View::Mine => "Míos",
        View::System => "Sistema",
        View::All => "Todos",
    };
    let title = format!("{view} ({}) · Tab cambia", visible.len());
    let items = visible
        .iter()
        .map(|e| format!("{}{}", if e.locked { "🔒 " } else { "" }, e.label));
    let list = List::new(items)
        .block(block(&title))
        .highlight_style(Style::new().add_modifier(Modifier::REVERSED));
    let mut state = ListState::default().with_selected(Some(app.selected));
    frame.render_stateful_widget(list, left, &mut state);

    let mut lines = Vec::new();
    if let Some(e) = app.current() {
        lines.push(Line::from(e.label.clone()).style(Style::new().add_modifier(Modifier::BOLD)));
        lines.push(Line::from(format!("Colección: {}", e.collection)));
        lines.push(Line::from(""));
        if let Some(target) = e.target() {
            let hint = if system::service_url(target).is_some() {
                "  (o abre)"
            } else {
                ""
            };
            lines.push(Line::from(vec![
                Span::styled("Servicio: ", Style::new().fg(Color::Cyan)),
                Span::styled(
                    // Sin caracteres de control en la terminal.
                    target.replace(|c: char| c.is_control(), "�"),
                    Style::new().add_modifier(Modifier::UNDERLINED),
                ),
                Span::styled(hint, Style::new().fg(Color::DarkGray)),
            ]));
        }
        for (k, v) in e.attributes.iter().filter(|(k, _)| k.as_str() != URL_KEY) {
            lines.push(Line::from(format!("{k} = {v}")));
        }
        lines.push(Line::from(""));
        match &app.revealed {
            Some((secret, _)) => {
                lines.push(Line::from("Valor:").style(Style::new().fg(Color::Red)));
                for part in String::from_utf8_lossy(secret).lines() {
                    // Sin caracteres de control en la terminal.
                    lines.push(Line::from(part.replace(|c: char| c.is_control(), "�")));
                }
            }
            None => lines.push(Line::from("Valor: ••••••••")),
        }
    }
    frame.render_widget(
        Paragraph::new(lines)
            .wrap(Wrap { trim: false })
            .block(block("Detalle")),
        right,
    );

    let left_secs = |since: std::time::Instant| {
        TIMEOUT.saturating_sub(since.elapsed()).as_secs_f32().ceil() as u64
    };
    let mut notice = Vec::new();
    if let Some((_, since)) = &app.clipboard {
        notice.push(format!("✔ Copiado: se borra en {} s", left_secs(*since)));
    }
    if let Some((_, since)) = &app.revealed {
        notice.push(format!("Visible {} s", left_secs(*since)));
    }
    if !app.message.is_empty() {
        notice.push(app.message.clone());
    }
    frame.render_widget(
        Paragraph::new(notice.join(" · ")).style(Style::new().fg(Color::Cyan)),
        status,
    );
    frame.render_widget(
        Paragraph::new("Enter/y copiar · espacio ver · o abrir · n nuevo · e editar · d borrar · / buscar · q salir")
            .style(Style::new().fg(Color::DarkGray)),
        help,
    );

    let label = app.current().map(|e| e.label.clone()).unwrap_or_default();
    match &app.mode {
        Mode::Password(action, password) => {
            let verb = match action {
                Action::Copy => "copiar",
                Action::Reveal => "ver",
                Action::Edit => "editar",
                Action::Delete => "borrar",
            };
            popup(
                frame,
                "Contraseña de usuario",
                vec![
                    Line::from(format!("Para {verb}: {label}")),
                    Line::from(format!("> {}▏", dots(password))),
                    Line::from(app.message.clone()),
                    Line::from("Enter confirmar · Esc cancelar"),
                ],
            );
        }
        Mode::New(f, at) => {
            let mark = |i: usize| if i == *at { "▶" } else { " " };
            popup(
                frame,
                "Nuevo secreto",
                vec![
                    Line::from(format!("{} Nombre:    {}", mark(0), f[0].as_str())),
                    Line::from(format!("{} URL/IP/ID: {}", mark(1), f[1].as_str())),
                    Line::from("             (atributo «url»; o lo abre)"),
                    Line::from(format!("{} Atributos: {}", mark(2), f[2].as_str())),
                    Line::from("             (clave=valor separados por espacio)"),
                    Line::from(format!("{} Valor:     {}", mark(3), dots(&f[3]))),
                    Line::from(app.message.clone()),
                    Line::from("Tab cambiar · Enter en Valor guarda · Esc cancela"),
                ],
            );
        }
        Mode::Edit(f, at) => {
            let mark = |i: usize| if i == *at { "▶" } else { " " };
            let editable = app
                .current()
                .is_some_and(|e| e.generic_attributes_text().is_some());
            let attrs = if editable {
                f[1].as_str()
            } else {
                "(tienen espacios: no se editan aquí)"
            };
            popup(
                frame,
                "Editar",
                vec![
                    Line::from(label),
                    Line::from(format!("{} URL/IP/ID: {}", mark(0), f[0].as_str())),
                    Line::from(format!("{} Atributos: {attrs}", mark(1))),
                    Line::from("             ⚠ otras apps lo buscan por sus atributos"),
                    Line::from(format!("{} Valor:     {}", mark(2), dots(&f[2]))),
                    Line::from("             (vacío = no cambiarlo)"),
                    Line::from(app.message.clone()),
                    Line::from("Tab cambiar · Enter en Valor guarda · Esc cancela"),
                ],
            );
        }
        Mode::ConfirmDelete => popup(
            frame,
            "Borrar",
            vec![
                Line::from(format!("¿Borrar «{label}»?")),
                Line::from("s = sí · cualquier otra tecla cancela"),
            ],
        ),
        Mode::List | Mode::Search => {}
    }
}
