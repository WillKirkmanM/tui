use crossterm::{
    cursor, event::{self, Event, KeyCode, KeyEvent, KeyEventKind}, execute, style::Print, terminal::{self, EnterAlternateScreen, LeaveAlternateScreen}
};
use std::io::{self, stdout, Stdout, Write};
use std::time::Duration;

struct Tui {
    stdout: Stdout,
}

impl Tui {
    /// Creates a new Tui.
    fn new() -> io::Result<Self> {
        let mut stdout = stdout();
        // Enter alternate screen and enable raw mode
        execute!(stdout, EnterAlternateScreen)?;
        terminal::enable_raw_mode()?;
        Ok(Self { stdout })
    }

    /// Exits the Tui, restoring the terminal to its original state.
    fn exit(&mut self) -> io::Result<()> {
        // Leave alternate screen and disable raw mode
        terminal::disable_raw_mode()?;
        execute!(self.stdout, LeaveAlternateScreen)?;
        Ok(())
    }
}

// Implement Drop to ensure the terminal is restored even on panic.
impl Drop for Tui {
    fn drop(&mut self) {
        // We ignore the result here because we can't do anything about an error during drop.
        let _ = self.exit();
    }
}

/// A cell in the terminal grid.
#[derive(Debug, Clone, PartialEq)]
struct Cell {
    char: char,
}

impl Default for Cell {
    fn default() -> Self {
        Self { char: ' ' }
    }
}

/// A buffer representing the terminal screen.
struct Buffer {
    width: u16,
    height: u16,
    cells: Vec<Cell>,
}

impl Buffer {
    fn new(width: u16, height: u16) -> Self {
        Self {
            width,
            height,
            cells: vec![Cell::default(); (width * height) as usize],
        }
    }

    /// Draws a string at the specified coordinates.
    fn draw_str(&mut self, x: u16, y: u16, s: &str) {
        for (i, c) in s.chars().enumerate() {
            let index = (y * self.width + x + i as u16) as usize;
            if index < self.cells.len() {
                self.cells[index].char = c;
            }
        }
    }
}

trait Widget {
    /// Renders the widget onto the buffer.
    fn render(&self, buffer: &mut Buffer);
}

/// A paragraph widget.
struct Paragraph<'a> {
    text: &'a str,
    x: u16,
    y: u16,
}

impl<'a> Widget for Paragraph<'a> {
    fn render(&self, buffer: &mut Buffer) {
        buffer.draw_str(self.x, self.y, self.text);
    }
}

/// The application's state.
struct App {
    counter: i32,
    should_quit: bool,
}

fn main() -> io::Result<()> {
    let mut tui = Tui::new()?;

    let mut app = App {
        counter: 0,
        should_quit: false,
    };

    let (width, height) = terminal::size()?;
    let mut current_buffer = Buffer::new(width, height);
    let mut prev_buffer = Buffer::new(width, height);

    while !app.should_quit {
        // --- DRAWING ---
        let counter_text = format!("Counter: {}", app.counter);
        let help_text = "Use '+' to increment, '-' to decrement, 'q' to quit.";

        Paragraph { text: &counter_text, x: 1, y: 1 }.render(&mut current_buffer);
        Paragraph { text: help_text, x: 1, y: 3 }.render(&mut current_buffer);

        // --- BUFFER DIFFING & RENDERING ---
        for y in 0..height {
            for x in 0..width {
                let current_cell_index = (y * width + x) as usize;
                let current_cell = &current_buffer.cells[current_cell_index];
                let prev_cell = &prev_buffer.cells[current_cell_index];

                if current_cell != prev_cell {
                    execute!(tui.stdout, cursor::MoveTo(x, y), Print(current_cell.char))?;
                }
            }
        }
        tui.stdout.flush()?;

        prev_buffer.cells = current_buffer.cells.clone();
        current_buffer = Buffer::new(width, height); // Clear buffer for next frame

        // --- EVENT HANDLING ---
        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(KeyEvent { code, kind: KeyEventKind::Press, .. }) = event::read()? {
                match code {
                    KeyCode::Char('q') => app.should_quit = true,
                    KeyCode::Char('+') | KeyCode::Char('=') => app.counter += 1,
                    KeyCode::Char('-') => app.counter -= 1,
                    _ => {}
                }
            }
        }
    }

    Ok(())
}