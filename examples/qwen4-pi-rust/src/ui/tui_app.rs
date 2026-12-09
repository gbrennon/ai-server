use std::io;

use crossterm::{
    event::{self, Event, KeyCode},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem},
    Terminal,
};

use crate::application::TaskService;

/// Ratatui-based UI that lists tasks and exits on q or Esc.
pub struct TuiApp<'a, S: TaskService> {
    service: &'a S,
}

impl<'a, S: TaskService + 'static> TuiApp<'a, S> {
    pub fn new(service: &'a S) -> Self {
        Self { service }
    }

    fn render(&self, f: &mut ratatui::Frame<'_>) -> io::Result<()> {
        let items: Vec<ListItem> = self
            .service
            .list_tasks()
            .into_iter()
            .map(|t| ListItem::new(Line::from(vec![Span::raw(t.display_label())])))
            .collect();

        // Simple full-screen list with a title block.
        let size = f.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(0)].as_ref())
            .split(size);

        let task_list = List::new(items).block(Block::default().borders(Borders::ALL).title("Tasks"));
        f.render_widget(task_list, chunks[1]);
        Ok(())
    }

    pub fn run(self) -> io::Result<()> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        crossterm::execute!(stdout, EnterAlternateScreen)?;

        let backend = CrosstermBackend::new(io::stdout());
        let mut term = Terminal::new(backend)?;

        loop {
            if event::poll(std::time::Duration::from_millis(100))? {
                match event::read()? {
                    Event::Key(k) => match k.code {
                        KeyCode::Char('q') | KeyCode::Esc => break,
                        _ => {}
                    },
                    _ => {}
                }
            } else {}

            term.draw(|f| { let _ = self.render(f); })?;
        }

        disable_raw_mode()?;
        crossterm::execute!(io::stdout(), LeaveAlternateScreen)?;
        Ok(())
    }
}

// Entry point for the interactive loop. Returns after user quits via key press.
pub fn run<S>(service: &S) -> io::Result<()>
where
    S: TaskService + Send + Sync + 'static,
{
    let app = TuiApp::new(service);
    app.run()
}

#[cfg(test)] mod tests {}