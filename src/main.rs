mod builtin;
mod command;
mod history;
mod types;

use crate::command::evaluate;
use crate::history::History;
use builtin::autocomplete_builtin;
use command::autocomplete_executable;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use itertools::Itertools;
use std::io::{self, Write};
use types::{EvalContext, ScopedFlush, ScopedRawMode, ShellControlCommand};

fn main() -> anyhow::Result<()> {
    let _raw_mode = ScopedRawMode::new(/*enable=*/ true)?;
    let _scoped_flush = ScopedFlush;
    let prompt_string = "\r$ ";

    let mut history = History::default();

    if let Some(histfile) = std::env::var_os("HISTFILE") {
        if !history.append_from_file(histfile.to_str().unwrap()).is_ok() {
            eprintln!("Failed to read history file {}", histfile.to_str().unwrap());
        }
    }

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

                    KeyCode::Up => {
                        if let Some(prev_input) = history.prev() {
                            print!("{}{prev_input}", "\x08 \x08".repeat(input.len()));
                            input = prev_input;
                        }
                    }

                    KeyCode::Down => {
                        if let Some(next_input) = history.next() {
                            print!("{}{next_input}", "\x08 \x08".repeat(input.len()));
                            input = next_input;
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

        let tokens = if let Some(tokens) = shlex::split(&input) {
            tokens.iter().map(|arg| arg.to_owned()).collect::<Vec<_>>()
        } else {
            Vec::new()
        };

        if tokens.is_empty() {
            continue;
        }

        let mut eval_contexts_chain = Vec::<EvalContext>::new();
        eval_contexts_chain.push(EvalContext::default());

        let mut token_iter = tokens.iter();
        while let Some(token) = token_iter.next() {
            if token == "|" {
                eval_contexts_chain.push(EvalContext::default());
                continue;
            }
            let current_context = eval_contexts_chain.last_mut().unwrap();
            if current_context.command.is_empty() {
                current_context.command = token.clone();
                continue;
            }
            if [">", "1>", ">>", "1>>", "2>", "2>>"].contains(&token.as_str()) {
                if let Some(file_name) = token_iter.next().cloned() {
                    if token == ">" || token == "1>" {
                        current_context.stdout = Some(file_name);
                    } else if token == ">>" || token == "1>>" {
                        current_context.stdout = Some(file_name);
                        current_context.append_stdout = true;
                    } else if token == "2>" {
                        current_context.stderr = Some(file_name);
                    } else if token == "2>>" {
                        current_context.stderr = Some(file_name);
                        current_context.append_stderr = true;
                    }
                } else {
                    eprintln!("Redirect argument missing");
                    continue 'repl;
                }
                continue;
            }
            current_context.args.push(token.clone());
        }

        history.push(input);
        match evaluate(&eval_contexts_chain, &mut history) {
            Ok(control_command) => match control_command {
                ShellControlCommand::Exit => {
                    break 'repl;
                }
                ShellControlCommand::Continue => {
                    continue 'repl;
                }
            },
            Err(err) => {
                println!("{err}");
            }
        }
    }

    if let Some(histfile) = std::env::var_os("HISTFILE") {
        if !history.append_to_file(histfile.to_str().unwrap()).is_ok() {
            eprintln!(
                "Failed to write history file {}",
                histfile.to_str().unwrap()
            );
        }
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
