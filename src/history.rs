use std::fs::{OpenOptions, read_to_string, write};
use std::io::Write;

#[derive(Default)]
pub struct History {
    commands: Vec<String>,
    append_commands: Vec<String>,
    selected: Option<usize>,
}

impl History {
    pub fn commands(&self) -> &Vec<String> {
        self.commands.as_ref()
    }

    pub fn push(&mut self, command: String) {
        self.commands.push(command.clone());
        self.append_commands.push(command);
        self.selected = None;
    }

    pub fn prev(&mut self) -> Option<String> {
        if self.commands.is_empty() {
            return None;
        }
        let new_selected = self.selected.map_or(self.commands.len() - 1, |selected| {
            if selected > 0 { selected - 1 } else { 0 }
        });
        self.selected = Some(new_selected);
        self.commands.get(new_selected).cloned()
    }

    pub fn next(&mut self) -> Option<String> {
        if self.commands.is_empty() || self.selected.is_none() {
            return None;
        }

        let current_selected = self.selected.unwrap();

        self.selected = if current_selected < self.commands.len() - 1 {
            Some(current_selected + 1)
        } else {
            None
        };

        if let Some(selected) = self.selected {
            self.commands.get(selected).cloned()
        } else {
            None
        }
    }

    pub fn append_from_file(&mut self, file_name: &str) -> anyhow::Result<()> {
        for line in read_to_string(file_name)?.lines() {
            self.commands.push(line.to_owned());
        }
        self.selected = None;
        Ok(())
    }

    pub fn write_to_file(&self, file_name: &str) -> anyhow::Result<()> {
        let output = format!("{}\n", self.commands.join("\n"));
        Ok(write(file_name, output)?)
    }

    pub fn append_to_file(&mut self, file_name: &str) -> anyhow::Result<()> {
        let output = format!("{}\n", self.append_commands.join("\n"));
        let mut file = OpenOptions::new()
            .write(true)
            .append(true)
            .create(true)
            .open(file_name)?;
        self.append_commands.clear();
        Ok(file.write_all(output.as_bytes())?)
    }
}
