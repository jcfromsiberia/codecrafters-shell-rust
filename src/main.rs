mod builtin;
mod command;
mod types;

use builtin::autocomplete_builtin;
use command::autocomplete_executable;
#[allow(unused_imports)]
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal,
};
use itertools::Itertools;
use std::io::{self, Write};
use types::{EvalContext, ScopedFlush, ScopedRawMode, ShellControlCommand};

fn main() -> anyhow::Result<()> {
    let _raw_mode = ScopedRawMode::new(/*enable=*/ true)?;
    let _scoped_flush = ScopedFlush;
    let prompt_string = "\r$ ";

    'repl: loop {
        print!("{prompt_string}");
        io::stdout().flush()?;

        let mut input = String::new();
        let mut tab_flag = false;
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
                        let builtin_completions = autocomplete_builtin(&input);
                        let mut command_completions = autocomplete_executable(&input);
                        let mut completions = builtin_completions;
                        completions.append(&mut command_completions);
                        if completions.is_empty() {
                            // Bell character
                            print!("\x07");
                            tab_flag = false;
                            continue 'input_loop;
                        }

                        completions = completions.into_iter().unique().collect();

                        // Comply with https://app.codecrafters.io/courses/shell/stages/wh6
                        if completions.len() == 1 {
                            let completion = &completions[0];
                            input.push_str(completion);
                            input.push(' ');
                            print!("{completion} ");
                        } else if tab_flag {
                            // Tab has been hit before
                            print!(
                                "\r\n{}\r\n{prompt_string}{input}",
                                completions
                                    .iter()
                                    .map(|completion| format!("{input}{completion}"))
                                    .sorted_by(|a, b| a.cmp(b))
                                    .join("  ")
                            );
                            continue 'input_loop;
                        } else {
                            // Check if there is a common prefix first
                            let prefix = longest_common_prefix(&completions);
                            if prefix.is_empty() {
                                // Bell character
                                print!("\x07");
                                tab_flag = true;
                                continue 'input_loop;
                            }
                            input.push_str(&prefix);
                            print!("{prefix}");
                        }
                    }

                    _ => {}
                }
                tab_flag = false;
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

fn longest_common_prefix(tokens: &Vec<String>) -> String {
    let mut prefix = String::new();
    if tokens.is_empty() {
        return String::new();
    }
    if tokens.len() == 1 {
        return tokens[0].clone();
    }

    let min_length = tokens
        .iter()
        .min_by(|a, b| a.len().cmp(&b.len()))
        .unwrap()
        .len();
    let mut current_pos = 0usize;

    while current_pos < min_length {
        let test_char = tokens[0].chars().nth(current_pos).unwrap();
        for token in tokens[1..].iter() {
            if token.chars().nth(current_pos).unwrap() != test_char {
                return prefix;
            }
        }
        prefix.push(test_char);
        current_pos += 1;
    }

    prefix
}
