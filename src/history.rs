use std::fs::{read_to_string, write};

#[derive(Default)]
pub struct History {
    commands: Vec<String>,
    selected: Option<usize>,
}

impl History {
    pub fn commands(&self) -> &Vec<String> {
        self.commands.as_ref()
    }

    pub fn push(&mut self, command: String) {
        self.commands.push(command);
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
            self.push(line.to_owned());
        }
        Ok(())
    }

    pub fn write_to_file(&self, file_name: &str) -> anyhow::Result<()> {
        let output = format!("{}\n", self.commands.join("\n"));
        Ok(write(file_name, output)?)
    }
}
