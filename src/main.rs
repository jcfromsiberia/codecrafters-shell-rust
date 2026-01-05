#[allow(unused_imports)]
use std::io::{self, Write};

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
        // FIXME: parse until special characters (; or |, etc.)
        if let Some((cmd, cmd_line)) = input.split_once(' ') {
            command = cmd.to_string();
            command_line_args_str = Some(cmd_line.to_string());
        } else {
            command = input;
        }

        // FIXME: handle single and double quotes
        let command_line_args = {
            if let Some(args) = command_line_args_str.as_ref() {
                args.split_whitespace().collect::<Vec<_>>()
            } else {
                Vec::new()
            }
        };

        // Match built-ins
        match command.as_str() {
            "exit" => break,
            "echo" => {
                println!("{}", command_line_args.join(" "));
                continue;
            }
            _ => (),
        }

        println!("{}: command not found", command);
    }
    io::stdout().flush().unwrap();
}
