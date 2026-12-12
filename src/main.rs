mod app;
mod content;
mod effects;
mod ui;

use ratatui::crossterm::event::{self, Event, KeyEventKind};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const TICK: Duration = Duration::from_millis(33);

fn main() -> std::io::Result<()> {
    let seed = SystemTime::now().duration_since(UNIX_EPOCH).map_or(1, |d| d.as_nanos() as u64);
    let mut app = app::App::new(seed);
    // init() also installs a panic hook that restores the terminal.
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, &mut app);
    ratatui::restore();
    result
}

fn run(terminal: &mut ratatui::DefaultTerminal, app: &mut app::App) -> std::io::Result<()> {
    let mut last = Instant::now();
    while !app.quit {
        terminal.draw(|f| ui::draw(f, app))?;
        if event::poll(TICK.saturating_sub(last.elapsed()))? {
            // Windows reports press and release; act on press only.
            if let Event::Key(k) = event::read()? {
                if k.kind == KeyEventKind::Press {
                    app.on_key(k.code);
                }
            }
        }
        if last.elapsed() >= TICK {
            app.on_tick();
            last = Instant::now();
        }
    }
    Ok(())
}
