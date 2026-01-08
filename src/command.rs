use crate::types::{EvalContext, ScopedRawMode};
use anyhow::Context;
use is_executable::IsExecutable;
use std::fs::{File, OpenOptions};
use std::path::PathBuf;
use std::process::{Command, ExitStatus, Stdio};

pub fn create_output_file(file_name: &str, append: bool) -> Option<File> {
    let mut opts = OpenOptions::new();
    opts.write(true).create(true);
    if append {
        opts.append(true);
    } else {
        opts.truncate(true);
    }
    opts.open(file_name).ok()
}

pub fn eval_command(context: &EvalContext) -> anyhow::Result<ExitStatus> {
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

    let _no_raw_mode = ScopedRawMode::new(/*enable=*/ false);
    Ok(process.spawn().context("Failed to spawn process")?.wait()?)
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

pub fn autocomplete_executable(partial_command: &str) -> Option<String> {
    let path_var = std::env::var_os("PATH");
    if let Some(paths) = path_var {
        let mut matches = Vec::new();
        for path in std::env::split_paths(&paths) {
            if let Ok(files) = std::fs::read_dir(path) {
                for file in files.filter_map(Result::ok) {
                    if let Some(file_name) = file.path().file_name() {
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

        matches.sort_by_key(|a| a.len());
        if let Some(completion) = matches.first() {
            return Some(completion.clone());
        }
    }
    None
}
