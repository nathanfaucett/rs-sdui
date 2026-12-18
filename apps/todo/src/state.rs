use reactive_ui::Paths;
use serde::{Deserialize, Serialize};

/// One visible filter of the todo list.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Filter {
    /// Every task.
    #[default]
    All,
    /// Tasks that are not complete.
    Active,
    /// Tasks that are complete.
    Completed,
}

/// One task.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize, Paths)]
#[serde(rename_all = "camelCase")]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub completed: bool,
}

/// Counts shown above the list.
///
/// Every field below declares a data-model path, so the view binds against the
/// path a state change writes.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize, Paths)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    /// The number of tasks that are not complete.
    pub remaining: usize,
    /// The number of tasks that are complete.
    pub completed: usize,
    /// Whether any task exists.
    pub has_todos: bool,
    /// Whether any task is not complete.
    pub has_active: bool,
    /// Whether any task is complete.
    pub has_completed: bool,
    /// The "N tasks remaining" caption.
    pub remaining_text: String,
}

impl Summary {
    /// The "N tasks remaining" caption of one count.
    #[must_use]
    pub fn caption(remaining: usize) -> String {
        format!(
            "{remaining} {} remaining",
            if remaining == 1 { "task" } else { "tasks" }
        )
    }

    /// Counts the tasks that remain and the tasks that are complete.
    #[must_use]
    pub fn from_todos(todos: &[Todo]) -> Self {
        let remaining = todos.iter().filter(|todo| !todo.completed).count();
        let completed = todos.len() - remaining;
        Self {
            remaining,
            completed,
            has_todos: !todos.is_empty(),
            has_active: remaining > 0,
            has_completed: completed > 0,
            remaining_text: Self::caption(remaining),
        }
    }
}

impl Default for Summary {
    /// The summary of an empty list, so the caption stays derived from the
    /// counts instead of defaulting to an empty string.
    fn default() -> Self {
        Self::from_todos(&[])
    }
}

/// A task that a filter shows.
impl Todo {
    /// Whether one filter shows this task.
    #[must_use]
    pub const fn matches(&self, filter: Filter) -> bool {
        match filter {
            Filter::All => true,
            Filter::Active => !self.completed,
            Filter::Completed => self.completed,
        }
    }
}
