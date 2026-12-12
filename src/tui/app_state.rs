use {
    crate::*,
    anyhow::Result,
    std::io::Write,
    termimad::crossterm::{
        QueueableCommand,
        cursor,
        event::{
            DisableMouseCapture,
            EnableMouseCapture,
        },
        terminal::{
            EnterAlternateScreen,
            LeaveAlternateScreen,
        },
    },
};

/// The state of the terminal, which is only modified
/// through methods acting on the terminal
struct TerminalState {
    headless: bool,
    mouse_captured: bool,
}

impl TerminalState {
    fn new(
        w: &mut W,
        headless: bool,
    ) -> Result<Self> {
        if !headless {
            w.queue(EnterAlternateScreen)?;
            w.queue(cursor::Hide)?;
            w.flush()?;
        }
        Ok(Self {
            headless,
            mouse_captured: false,
        })
    }
    fn set_mouse_capture(
        &mut self,
        w: &mut W,
        capture: bool,
    ) -> Result<()> {
        if self.headless || capture == self.mouse_captured {
            return Ok(());
        }
        if capture {
            w.queue(EnableMouseCapture)?;
        } else {
            w.queue(DisableMouseCapture)?;
        }
        self.mouse_captured = capture;
        Ok(())
    }
    fn restore(
        self,
        w: &mut W,
    ) -> Result<()> {
        if !self.headless {
            if self.mouse_captured {
                w.queue(DisableMouseCapture)?;
            }
            w.queue(cursor::Show)?;
            w.queue(LeaveAlternateScreen)?;
        }
        w.flush()?;
        Ok(())
    }
}

/// The state of the application which persists between missions
pub struct AppState {
    terminal: TerminalState,
    /// Dismissals and filtering state
    pub filter: Filter,
}

impl AppState {
    /// Create the application state, preparing the terminal
    /// unless in headless mode
    pub fn new(
        w: &mut W,
        headless: bool,
    ) -> Result<Self> {
        Ok(Self {
            terminal: TerminalState::new(w, headless)?,
            filter: Default::default(),
        })
    }
    pub fn headless(&self) -> bool {
        self.terminal.headless
    }
    pub fn mouse_captured(&self) -> bool {
        self.terminal.mouse_captured
    }
    /// Enable or disable the mouse capture (no-op in headless mode)
    pub fn set_mouse_capture(
        &mut self,
        w: &mut W,
        capture: bool,
    ) -> Result<()> {
        self.terminal.set_mouse_capture(w, capture)
    }
    /// Restore the terminal in the state it was before bacon
    pub fn restore_terminal(
        self,
        w: &mut W,
    ) -> Result<()> {
        self.terminal.restore(w)
    }
}
