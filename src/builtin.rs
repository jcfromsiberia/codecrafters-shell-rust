use crate::history::History;
use crate::types::{EvalContext, ShellControlCommand};
use std::io::Write;

const BUILTINS: [&str; 6] = ["exit", "echo", "type", "pwd", "cd", "history"];

pub fn is_builtin(command: &str) -> bool {
    BUILTINS.contains(&command)
}

pub fn autocomplete_builtin(partial_command: &str) -> Vec<String> {
    let mut matches = Vec::new();
    for builtin in BUILTINS {
        if builtin.starts_with(partial_command) {
            matches.push(builtin.trim_start_matches(partial_command).to_string());
        }
    }
    matches
}

pub fn eval_builtin<T: Write>(
    context: &EvalContext,
    mut stdout: T,
    history: &History,
) -> ShellControlCommand {
    match context.command.as_str() {
        "exit" => ShellControlCommand::Exit,
        "echo" => {
            let _ = stdout.write_fmt(format_args!("{}\n", context.args.join(" ")));
            ShellControlCommand::Continue
        }
        "type" => {
            let arg0 = context.args.first();
            if let Some(cmd) = arg0 {
                if is_builtin(&cmd.as_str()) {
                    let _ = stdout.write_fmt(format_args!("{} is a shell builtin\n", cmd));
                    ShellControlCommand::Continue
                } else if let Some(executable_path) = crate::command::locate_executable(cmd) {
                    let _ = stdout.write_fmt(format_args!(
                        "{} is {}\n",
                        cmd,
                        executable_path.display()
                    ));
                    ShellControlCommand::Continue
                } else {
                    let _ = stdout.write_fmt(format_args!("{}: not found\n", cmd));
                    ShellControlCommand::Continue
                }
            } else {
                ShellControlCommand::Continue
            }
        }
        "pwd" => {
            let current_dir = std::env::current_dir();
            if let Ok(current_dir) = current_dir {
                let _ = stdout.write_fmt(format_args!("{}\n", current_dir.display()));
                ShellControlCommand::Continue
            } else {
                let _ = stdout.write_all(b"pwd: failed to get current directory");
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
                    let _ = stdout.write_fmt(format_args!(
                        "cd: {}: No such file or directory\n",
                        &target_dir
                    ));
                    ShellControlCommand::Continue
                }
            } else {
                let _ = stdout.write_all(b"cd: No such file or directory\n");
                ShellControlCommand::Continue
            }
        }
        "history" => {
            for (index, command) in history.commands().iter().enumerate() {
                let _ = stdout.write_fmt(format_args!("{:>5}  {}\n", index + 1, command));
            }
            let _ = stdout.write_fmt(format_args!(
                "{:>5}  history\n",
                history.commands().len() + 1
            ));
            ShellControlCommand::Continue
        }
        _ => ShellControlCommand::Continue,
    }
}
