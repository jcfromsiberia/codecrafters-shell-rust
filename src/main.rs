#[allow(unused_imports)]
use std::io::{self, Write};

const BUILTINS: [&str; 3] = ["exit", "echo", "type"];

enum ShellControlCommand {
    Exit,
    Continue,
    Skip,
}

enum ShellOutput {
    Stdout(String),
    Stderr(String),
}
fn eval_builtin(
    command: &String,
    args: &Vec<String>,
) -> (Option<ShellOutput>, ShellControlCommand) {
    match command.as_str() {
        "exit" => (None, ShellControlCommand::Exit),
        "echo" => (
            Some(ShellOutput::Stdout(args.join(" ").to_string())),
            ShellControlCommand::Continue,
        ),
        "type" => {
            let arg0 = args.get(0);
            if let Some(cmd) = arg0 {
                if BUILTINS.contains(&cmd.as_str()) {
                    (
                        Some(ShellOutput::Stdout(format!("{} is a shell builtin", cmd))),
                        ShellControlCommand::Continue,
                    )
                } else {
                    (
                        Some(ShellOutput::Stdout(format!("{}: not found", cmd))),
                        ShellControlCommand::Continue,
                    )
                }
            } else {
                (None, ShellControlCommand::Continue)
            }
        }
        _ => (None, ShellControlCommand::Skip),
    }
}

fn main() {
    loop {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input = input.trim().to_string();
        if input.is_empty() {
            continue;
        }

        let command: String;
        let mut command_line_args_str: Option<String> = None;
        // FIXME: parse until special characters (;, |, etc.)
        if let Some((cmd, cmd_line)) = input.split_once(' ') {
            command = cmd.to_string();
            command_line_args_str = Some(cmd_line.to_string());
        } else {
            command = input;
        }

        // FIXME: handle single and double quotes
        let command_line_args = {
            if let Some(args) = command_line_args_str.as_ref() {
                args.split_whitespace()
                    .map(|arg| arg.to_owned())
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            }
        };

        let result = eval_builtin(&command, &command_line_args);
        match result.0 {
            Some(ShellOutput::Stdout(stdout)) => {
                println!("{}", stdout);
            }
            Some(ShellOutput::Stderr(stderr)) => {
                eprintln!("{}", stderr);
            }
            None => {}
        }
        match result.1 {
            ShellControlCommand::Exit => {
                break;
            }
            ShellControlCommand::Continue => {
                continue;
            }
            ShellControlCommand::Skip => {}
        }

        println!("{}: command not found", command);
    }
    io::stdout().flush().unwrap();
}
