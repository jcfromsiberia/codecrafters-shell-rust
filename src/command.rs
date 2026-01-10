use crate::builtin::{eval_builtin, is_builtin};
use crate::types::{EvalContext, ScopedRawMode, ShellControlCommand};
use anyhow::Context;
use is_executable::IsExecutable;
use itertools::{Itertools, Position};
use std::fs::{File, OpenOptions};
use std::io::{Read, pipe};
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub fn create_output_file(file_name: &str, append: bool) -> anyhow::Result<File> {
    let mut opts = OpenOptions::new();
    opts.write(true).create(true);
    if append {
        opts.append(true);
    } else {
        opts.truncate(true);
    }
    Ok(opts.open(file_name)?)
}

pub fn evaluate(context_chain: &Vec<EvalContext>) -> anyhow::Result<ShellControlCommand> {
    let mut last_stdin = None;
    let mut children = Vec::new();
    let _scoped_raw_mode = ScopedRawMode::new(false);
    for (pos, context) in context_chain.iter().with_position() {
        let is_last = pos == Position::Last || pos == Position::Only;

        if is_builtin(&context.command) {
            // Goddamned tests!!! No builtins produce stderr output! But they test if 2>
            // file gets created
            if let Some(file_name) = &context.stderr {
                let _ = create_output_file(&file_name, context.append_stderr)?;
            }

            let result = if let Some(file_name) = &context.stdout {
                let file = create_output_file(&file_name, context.append_stdout)?;
                eval_builtin(&context, &file)
            } else {
                let (mut reader, writer) = pipe()?;
                let result = eval_builtin(&context, &writer);
                if is_last {
                    drop(writer);
                    let mut output = String::new();
                    reader.read_to_string(&mut output)?;
                    print!("{output}");
                } else {
                    last_stdin = Some(reader);
                }
                result
            };
            if result == ShellControlCommand::Exit {
                return Ok(ShellControlCommand::Exit);
            } else {
                continue;
            }
        }

        locate_executable(&context.command)
            .context(format!("{}: command not found", &context.command))?;
        let mut process = Command::new(&context.command);
        process.args(&context.args);

        if let Some(stdin) = last_stdin.take() {
            process.stdin(stdin);
        } else {
            process.stdin(Stdio::piped());
        }

        if let Some(file_name) = &context.stdout {
            let file = create_output_file(&file_name, context.append_stdout)?;
            process.stdout(file);
        } else {
            if is_last {
                process.stdout(Stdio::inherit());
            } else {
                let (reader, writer) = pipe()?;
                process.stdout(writer);
                last_stdin = Some(reader);
            }
        }

        if let Some(file_name) = &context.stderr {
            let file = create_output_file(&file_name, context.append_stderr)?;
            process.stderr(file);
        } else {
            process.stderr(Stdio::inherit());
        }
        children.push(process.spawn().context("Failed to spawn process")?);
    }

    for mut child in children {
        child.wait().context("Failed to wait on child process")?;
    }

    Ok(ShellControlCommand::Continue)
}

pub fn locate_executable(command: &str) -> Option<PathBuf> {
    let path_var = std::env::var_os("PATH");
    if let Some(paths) = path_var {
        for mut path in std::env::split_paths(&paths) {
            path.push(command);
            if cfg!(windows) {
                path.set_extension("exe");
            }
            if path.is_file() && path.is_executable() {
                return Some(path);
            }
        }
    }
    None
}

pub fn autocomplete_executable(partial_command: &str) -> Vec<String> {
    let path_var = std::env::var_os("PATH");
    if let Some(paths) = path_var {
        let mut matches = Vec::new();
        for path in std::env::split_paths(&paths) {
            if let Ok(files) = std::fs::read_dir(path) {
                for file in files.filter_map(Result::ok) {
                    if file.path().is_executable()
                        && let Some(file_name) = file.path().file_name()
                    {
                        let mut name = file_name.display().to_string();
                        if name.starts_with(partial_command) {
                            name = name.trim_start_matches(partial_command).to_owned();
                            if cfg!(windows) {
                                name = name.trim_end_matches(".exe").to_owned();
                            }
                            matches.push(name);
                        }
                    }
                }
            }
        }
        matches
    } else {
        Vec::new()
    }
}
