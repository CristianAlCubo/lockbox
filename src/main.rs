mod app;
mod store;
mod system;
#[cfg(test)]
mod tests;
mod ui;

use ratatui::crossterm::event::{self, Event, KeyEventKind};
use std::time::Duration;

fn main() -> anyhow::Result<()> {
    if let Some(arg) = std::env::args().nth(1) {
        match arg.as_str() {
            "-V" | "--version" => println!("llavero {}", env!("CARGO_PKG_VERSION")),
            _ => println!("Uso: llavero [--version | --help]\nTUI para el llavero de Linux."),
        }
        return Ok(());
    }
    let mut app = app::App::new(Some(store::Store::open()?));
    let mut terminal = ratatui::init();
    let result = (|| -> anyhow::Result<()> {
        while !app.quit {
            terminal.draw(|f| ui::draw(f, &app))?;
            if event::poll(Duration::from_millis(250))?
                && let Event::Key(key) = event::read()?
                && key.kind == KeyEventKind::Press
            {
                app.key(key);
            }
            app.tick();
        }
        Ok(())
    })();
    app.clear_clipboard();
    ratatui::restore();
    result
}
