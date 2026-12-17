use reactive_ui::DataPath;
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

/// Typed paths into the todo data model.
///
/// The view and the function resolver use these accessors instead of path
/// strings, so a rename of the data model has one place to change.
#[derive(Clone, Copy, Debug, Default)]
pub struct TodoPaths;

/// Typed paths below one task ID.
#[derive(Clone, Debug)]
pub struct TodoItemPaths(DataPath);

impl TodoPaths {
    /// The draft title being edited.
    #[must_use]
    pub fn draft(self) -> DataPath {
        DataPath::root().segment("draft")
    }

    /// The "N tasks remaining" caption.
    #[must_use]
    pub fn remaining_text(self) -> DataPath {
        DataPath::root().segment("summary").segment("remainingText")
    }

    /// Paths below one task ID.
    #[must_use]
    pub fn todo(self, id: u64) -> TodoItemPaths {
        TodoItemPaths(DataPath::root().segment("todos").index(id))
    }
}

impl TodoItemPaths {
    /// The task title.
    #[must_use]
    pub fn title(&self) -> DataPath {
        self.0.clone().segment("title")
    }
}

/// One task.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub completed: bool,
}

/// Counts shown above the list.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub remaining: usize,
    pub completed: usize,
    pub has_todos: bool,
    pub has_active: bool,
    pub has_completed: bool,
}

impl Summary {
    /// The "N tasks remaining" caption.
    #[must_use]
    pub fn remaining_text(&self) -> String {
        format!(
            "{} {} remaining",
            self.remaining,
            if self.remaining == 1 { "task" } else { "tasks" }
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
        }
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
