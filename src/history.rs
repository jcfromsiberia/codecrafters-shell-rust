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
}
