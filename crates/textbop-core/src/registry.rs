use crate::action::{Action, ActionError, ActionOutput, Params};

/// Registry of all available actions.
pub struct Registry {
    actions: Vec<Box<dyn Action>>,
}

impl Registry {
    pub fn new(actions: Vec<Box<dyn Action>>) -> Self {
        let mut actions = actions;
        actions.sort_by(|a, b| a.id().cmp(b.id()));
        Self { actions }
    }

    pub fn all(&self) -> &[Box<dyn Action>] {
        &self.actions
    }

    pub fn get(&self, id: &str) -> Option<&dyn Action> {
        self.actions
            .iter()
            .find(|a| a.id() == id)
            .map(|a| a.as_ref())
    }

    pub fn run(&self, id: &str, input: &str, params: &Params) -> Result<ActionOutput, ActionError> {
        let action = self
            .get(id)
            .ok_or_else(|| ActionError::new(format!("unknown action: {id}")))?;
        action.run(input, params)
    }
}
