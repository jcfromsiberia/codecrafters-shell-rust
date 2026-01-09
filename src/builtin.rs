use crate::types::{EvalContext, ShellControlCommand};
use std::io::Write;

const BUILTINS: [&str; 5] = ["exit", "echo", "type", "pwd", "cd"];

pub fn autocomplete_builtin(partial_command: &str) -> Vec<String> {
    let mut matches = Vec::new();
    for builtin in BUILTINS {
        if builtin.starts_with(partial_command) {
            matches.push(builtin.trim_start_matches(partial_command).to_string());
        }
    }
    matches
}

pub fn eval_builtin(context: &EvalContext) -> ShellControlCommand {
    let stdout_file = if let Some(file_name) = &context.stdout {
        if let Some(file) = crate::command::create_output_file(file_name, context.append_stdout) {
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
        crate::command::create_output_file(stderr, context.append_stderr);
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
            stdout(format!("{}\n", context.args.join(" ")));
            ShellControlCommand::Continue
        }
        "type" => {
            let arg0 = context.args.first();
            if let Some(cmd) = arg0 {
                if BUILTINS.contains(&cmd.as_str()) {
                    stdout(format!("{} is a shell builtin\n", cmd));
                    ShellControlCommand::Continue
                } else if let Some(executable_path) = crate::command::locate_executable(cmd) {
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
            let home_dir = std::env::home_dir().map(|dir| dir.display().to_string());
            let arg0 = context.args.first();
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
