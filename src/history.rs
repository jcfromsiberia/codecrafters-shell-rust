pub struct History {
    commands: Vec<String>,
}

impl History {
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }

    pub fn commands(&self) -> &Vec<String> {
        self.commands.as_ref()
    }

    pub fn push(&mut self, command: String) {
        self.commands.push(command);
    }
}
