use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    id: Uuid,
    title: String,
    completed: bool,
}

impl Task {
    pub fn new(title: impl Into<String>) -> Self {
        Self { id: Uuid::new_v4(), title: title.into(), completed: false }
    }

    pub fn with_id(id: Uuid, title: impl Into<String>, completed: bool) -> Self {
        Self { id, title: title.into(), completed }
    }

    pub fn id(&self) -> Uuid { self.id }
    pub fn title(&self) -> &str { &self.title }
    pub fn is_completed(&self) -> bool { self.completed }

    pub fn toggle_completion(&mut self) { self.completed = !self.completed; }

    pub fn display_label(&self) -> String {
        let status = if self.completed { "[x]" } else { "[ ]" };
        format!("{status} {}", self.title)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_task_is_not_completed() {
        let t = Task::new("write tests");
        assert!(!t.is_completed());
        assert_eq!(t.display_label(), "[ ] write tests");
    }

    #[test]
    fn toggle_flips_state() {
        let mut t = Task::with_id(Uuid::nil(), "ship it", false);
        t.toggle_completion();
        assert!(t.is_completed());
        assert_eq!(t.display_label(), "[x] ship it");

        t.toggle_completion();
        assert!(!t.is_completed());
    }

    #[test]
    fn ids_are_unique_by_default() {
        let a = Task::new("a");
        let b = Task::new("b");
        assert_ne!(a.id(), b.id());
    }
}
