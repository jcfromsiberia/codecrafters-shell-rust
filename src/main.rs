mod builtin;
mod command;
mod types;

use crate::builtin::autocomplete_builtin;
use crate::command::autocomplete_executable;
use crate::types::ScopedFlush;
#[allow(unused_imports)]
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal,
};
use std::io::{self, Write};
use types::{EvalContext, ScopedRawMode, ShellControlCommand};

fn main() -> anyhow::Result<()> {
    let _raw_mode = ScopedRawMode::new(/*enable=*/ true)?;
    let _scoped_flush = ScopedFlush;

    'repl: loop {
        print!("\r$ ");
        io::stdout().flush()?;

        let mut input = String::new();
        'input_loop: loop {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                let _scoped_flush = ScopedFlush;

                match key.code {
                    KeyCode::Enter => {
                        print!("\r\n");
                        break 'input_loop;
                    }

                    KeyCode::Char('j') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        print!("\r\n");
                        break 'input_loop;
                    }

                    KeyCode::Char(chr) => {
                        input.push(chr);
                        print!("{chr}");
                    }

                    KeyCode::Backspace => {
                        if !input.is_empty() {
                            input.pop();
                            // erase last char in raw mode
                            print!("\x08 \x08");
                        }
                    }

                    KeyCode::Tab => {
                        if let Some(builtin_completion) = autocomplete_builtin(&input) {
                            input.push_str(&builtin_completion);
                            input.push(' ');
                            print!("{builtin_completion} ");
                        } else if let Some(command_completion) = autocomplete_executable(&input) {
                            input.push_str(&command_completion);
                            input.push(' ');
                            print!("{command_completion} ");
                        } else {
                            // Bell character
                            print!("\x07");
                        }
                    }

                    _ => {}
                }
            }
        }

        input = input.trim().to_string();
        if input.is_empty() {
            continue;
        }

        // FIXME: parse until special characters (;, |, etc.)
        let tokens = if let Some(tokens) = shlex::split(&input) {
            tokens.iter().map(|arg| arg.to_owned()).collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        if tokens.is_empty() {
            continue;
        }

        let command = tokens[0].to_owned();
        let mut command_line_args = tokens[1..].to_vec();

        let mut context = EvalContext::default();
        while let Some(index) = command_line_args.iter().position(|arg| {
            arg == ">" || arg == "1>" || arg == "2>" || arg == ">>" || arg == "1>>" || arg == "2>>"
        }) {
            if index == command_line_args.len() - 1 {
                eprintln!("Redirect argument missing");
                continue 'repl;
            }
            let marker = &command_line_args[index];
            let file_name = &command_line_args[index + 1];
            if marker == ">" || marker == "1>" {
                context.stdout = Some(file_name.clone());
            } else if marker == ">>" || marker == "1>>" {
                context.stdout = Some(file_name.clone());
                context.append_stdout = true;
            } else if marker == "2>" {
                context.stderr = Some(file_name.clone());
            } else if marker == "2>>" {
                context.stderr = Some(file_name.clone());
                context.append_stderr = true;
            }

            command_line_args.remove(index + 1);
            command_line_args.remove(index);
        }

        context.command = command;
        context.args = command_line_args;

        let _scoped_flush = ScopedFlush;
        match builtin::eval_builtin(&context) {
            ShellControlCommand::Exit => {
                break;
            }
            ShellControlCommand::Continue => {
                continue;
            }
            ShellControlCommand::Fallthrough => {}
        }

        if command::eval_command(&context).is_ok() {
            continue;
        }

        println!("{}: command not found", context.command);
    }
    Ok(())
}
