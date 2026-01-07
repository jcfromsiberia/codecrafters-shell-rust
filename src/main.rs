use anyhow::Context;
use is_executable::IsExecutable;
use std::fs::{File, OpenOptions};
#[allow(unused_imports)]
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};

fn main() {
    'repl: loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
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

        let result = eval_builtin(&context);

        match result {
            ShellControlCommand::Exit => {
                break;
            }
            ShellControlCommand::Continue => {
                continue;
            }
            ShellControlCommand::Fallthrough => {}
        }

        if let Ok(_) = eval_command(&context) {
            continue;
        }

        println!("{}: command not found", context.command);
    }
    io::stdout().flush().unwrap();
}

const BUILTINS: [&str; 5] = ["exit", "echo", "type", "pwd", "cd"];

#[derive(Default)]
struct EvalContext {
    command: String,
    args: Vec<String>,
    stdout: Option<String>,
    append_stdout: bool,
    stderr: Option<String>,
    append_stderr: bool,
}

#[allow(unused)]
enum ShellControlCommand {
    Exit,
    Continue,
    Fallthrough,
}

fn create_output_file(file_name: &String, append: bool) -> Option<File> {
    let mut opts = OpenOptions::new();
    opts.write(true).create(true);
    if append {
        opts.append(true);
    } else {
        opts.create(true).truncate(true);
    }
    opts.open(file_name).ok()
}

fn eval_builtin(context: &EvalContext) -> ShellControlCommand {
    let stdout_file = if let Some(file_name) = &context.stdout {
        if let Some(file) = create_output_file(file_name, context.append_stdout) {
            Some(file)
        } else {
            eprintln!("Shell: Failed to create file {}", file_name);
            None
        }
    } else {
        None
    };

    // No requirement for stderr output for builtins so far
    if let Some(stderr) = &context.stderr {
        create_output_file(stderr, context.append_stderr);
    }

    let stdout = move |output: String| {
        if let Some(mut file) = stdout_file {
            file.write_all(output.as_bytes()).ok();
        } else {
            print!("{}", output);
        }
    };

    match context.command.as_str() {
        "exit" => ShellControlCommand::Exit,
        "echo" => {
            stdout(format!("{}\n", context.args.join(" ").to_string()));
            ShellControlCommand::Continue
        }
        "type" => {
            let arg0 = context.args.get(0);
            if let Some(cmd) = arg0 {
                if BUILTINS.contains(&cmd.as_str()) {
                    stdout(format!("{} is a shell builtin\n", cmd));
                    ShellControlCommand::Continue
                } else if let Some(executable_path) = locate_executable(cmd) {
                    stdout(format!("{} is {}\n", cmd, executable_path.display()));
                    ShellControlCommand::Continue
                } else {
                    stdout(format!("{}: not found\n", cmd));
                    ShellControlCommand::Continue
                }
            } else {
                ShellControlCommand::Continue
            }
        }
        "pwd" => {
            let current_dir = std::env::current_dir();
            if let Ok(current_dir) = current_dir {
                stdout(format!("{}\n", current_dir.display()));
                ShellControlCommand::Continue
            } else {
                stdout("pwd: failed to get current directory".to_owned());
                ShellControlCommand::Continue
            }
        }
        "cd" => {
            let home_dir = {
                if let Some(home_dir) = std::env::home_dir() {
                    Some(home_dir.display().to_string())
                } else {
                    None
                }
            };
            let arg0 = context.args.get(0);
            let target_dir: Option<String> = {
                if let Some(arg) = arg0 {
                    if let Some(home_dir) = home_dir {
                        Some(arg.replace("~", &home_dir))
                    } else {
                        Some(arg.clone())
                    }
                } else {
                    home_dir
                }
            };

            if let Some(target_dir) = target_dir {
                if std::env::set_current_dir(&target_dir).is_ok() {
                    ShellControlCommand::Continue
                } else {
                    stdout(format!("cd: {}: No such file or directory\n", &target_dir));
                    ShellControlCommand::Continue
                }
            } else {
                stdout("cd: No such file or directory\n".to_owned());
                ShellControlCommand::Continue
            }
        }
        _ => ShellControlCommand::Fallthrough,
    }
}

fn eval_command(context: &EvalContext) -> anyhow::Result<ExitStatus> {
    locate_executable(&context.command).context("Failed to find executable")?;
    let mut process = Command::new(&context.command);
    process.args(&context.args);

    if let Some(file_name) = &context.stdout {
        let file = create_output_file(file_name, context.append_stdout)
            .context("Failed to create file")?;
        process.stdout(file);
    } else {
        process.stdout(Stdio::inherit());
    }

    if let Some(file_name) = &context.stderr {
        let file = create_output_file(file_name, context.append_stderr)
            .context("Failed to create file")?;
        process.stderr(file);
    } else {
        process.stderr(Stdio::inherit());
    }

    Ok(process.spawn().context("Failed to spawn process")?.wait()?)
}

fn locate_executable(command: &String) -> Option<PathBuf> {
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
