//! Pure state transitions for the todo list.

use reactive_ui::{Paths, write_path};
use serde_json::{Map, Value, json};

use crate::state::{Filter, Summary, SummaryPaths, Todo, TodoPaths};

/// One todo list.
///
/// Field names shape the data-model paths the view binds against, and
/// `filter` and `next_id` stay out of the data model.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Paths)]
#[serde(rename_all = "camelCase")]
pub struct TodoApp {
    pub draft: String,
    pub todos: Vec<Todo>,
    #[paths(skip)]
    pub filter: Filter,
    #[paths(skip)]
    pub next_id: u64,
    #[serde(default)]
    pub summary: Summary,
}

impl Default for TodoApp {
    fn default() -> Self {
        Self {
            draft: String::new(),
            todos: Vec::new(),
            filter: Filter::default(),
            next_id: 1,
            summary: Summary::default(),
        }
    }
}

impl TodoApp {
    /// Project the live state into the data model the view binds against.
    ///
    /// Function calls resolve their `@path` arguments against this projection,
    /// so the view and the resolver share one definition of every path. The
    /// projection writes at typed paths, so no data-model key is written by
    /// hand.
    #[must_use]
    pub fn data_model(&self) -> Value {
        let paths = Self::paths();
        let mut model = Value::Object(Map::new());
        write_path(&mut model, &paths.draft(), json!(self.draft));
        write_path(
            &mut model,
            &paths.summary().remaining_text(),
            json!(self.summary.remaining_text),
        );
        for todo in &self.todos {
            write_path(&mut model, &paths.todos(todo.id).title(), json!(todo.title));
        }
        model
    }

    /// Adds a trimmed title and advances the next ID.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty title or an exhausted ID space.
    pub fn add_title(&self, title: &str) -> Result<Self, String> {
        let title = non_empty_title(title)?;
        let next_id = self
            .next_id
            .checked_add(1)
            .ok_or_else(|| "todo ID space exhausted".to_owned())?;
        let mut next = self.clone();
        next.todos.push(Todo {
            id: self.next_id,
            title,
            completed: false,
        });
        next.next_id = next_id;
        next.draft.clear();
        next.refresh_summary();
        Ok(next)
    }

    /// Renames the task identified by the command arguments.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty title or a missing task.
    pub fn rename(&self, id: u64, title: &str) -> Result<Self, String> {
        let title = non_empty_title(title)?;
        let mut next = self.clone();
        let todo = next
            .todos
            .iter_mut()
            .find(|todo| todo.id == id)
            .ok_or_else(|| format!("todo {id} no longer exists"))?;
        todo.title = title;
        Ok(next)
    }

    /// Toggles the completion state of the identified task.
    ///
    /// # Errors
    ///
    /// Returns an error for a missing task.
    pub fn toggle(&self, id: u64) -> Result<Self, String> {
        let mut next = self.clone();
        let todo = next
            .todos
            .iter_mut()
            .find(|todo| todo.id == id)
            .ok_or_else(|| format!("todo {id} no longer exists"))?;
        todo.completed = !todo.completed;
        next.refresh_summary();
        Ok(next)
    }

    /// Removes the identified task.
    ///
    /// # Errors
    ///
    /// Returns an error for a missing task.
    pub fn remove(&self, id: u64) -> Result<Self, String> {
        if !self.todos.iter().any(|todo| todo.id == id) {
            return Err(format!("todo {id} no longer exists"));
        }
        let mut next = self.clone();
        next.todos.retain(|todo| todo.id != id);
        next.refresh_summary();
        Ok(next)
    }

    /// Selects one filter.
    #[must_use]
    pub fn with_filter(&self, filter: Filter) -> Self {
        let mut next = self.clone();
        next.filter = filter;
        next
    }

    /// Removes every complete task.
    #[must_use]
    pub fn clear_completed(&self) -> Self {
        let mut next = self.clone();
        next.todos.retain(|todo| !todo.completed);
        next.refresh_summary();
        next
    }

    /// Recounts the summary.
    pub fn refresh_summary(&mut self) {
        self.summary = Summary::from_todos(&self.todos);
    }

    /// The tasks one filter shows.
    #[must_use]
    pub fn visible(&self) -> Vec<Todo> {
        self.todos
            .iter()
            .filter(|todo| todo.matches(self.filter))
            .cloned()
            .collect()
    }
}

fn non_empty_title(title: &str) -> Result<String, String> {
    let title = title.trim();
    if title.is_empty() {
        Err("a todo needs a non-empty string title".to_owned())
    } else {
        Ok(title.to_owned())
    }
}
