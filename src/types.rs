use crossterm::terminal;
use std::io::Write;

#[derive(Default)]
pub struct EvalContext {
    pub command: String,
    pub args: Vec<String>,
    pub stdout: Option<String>,
    pub append_stdout: bool,
    pub stderr: Option<String>,
    pub append_stderr: bool,
}

#[allow(unused)]
pub enum ShellControlCommand {
    Exit,
    Continue,
    Fallthrough,
}

pub struct ScopedRawMode {
    enable: bool,
}
impl ScopedRawMode {
    pub fn new(enable: bool) -> anyhow::Result<Self> {
        if enable {
            terminal::enable_raw_mode()?;
        } else {
            terminal::disable_raw_mode()?;
        }
        Ok(Self { enable })
    }
}
impl Drop for ScopedRawMode {
    fn drop(&mut self) {
        if self.enable {
            terminal::disable_raw_mode().ok();
        } else {
            terminal::enable_raw_mode().ok();
        }
    }
}

pub struct ScopedFlush;

impl Drop for ScopedFlush {
    fn drop(&mut self) {
        std::io::stdout().flush().ok();
        std::io::stderr().flush().ok();
    }
}
