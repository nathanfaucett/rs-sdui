use sdui::{ActionResult, BoxError};

use crate::state::{Filter, Todo, TodoApp};

impl TodoApp {
    /// Adds a trimmed title and advances the next ID.
    ///
    /// # Errors
    ///
    /// Returns an error for an empty title or an exhausted ID space.
    pub fn add_title(&self, title: &str) -> ActionResult<Self> {
        let title = non_empty_title(title)?;
        let next_id = self
            .next_id
            .checked_add(1)
            .ok_or("todo ID space exhausted")?;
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
    pub fn rename(&self, id: u64, title: &str) -> ActionResult<Self> {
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
    pub fn toggle(&self, id: u64) -> ActionResult<Self> {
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
    pub fn remove(&self, id: u64) -> ActionResult<Self> {
        if !self.todos.iter().any(|todo| todo.id == id) {
            return Err(format!("todo {id} no longer exists").into());
        }
        let mut next = self.clone();
        next.todos.retain(|todo| todo.id != id);
        next.refresh_summary();
        Ok(next)
    }

    #[must_use]
    pub fn with_filter(&self, filter: Filter) -> Self {
        Self {
            filter,
            ..self.clone()
        }
    }

    #[must_use]
    pub fn clear_completed(&self) -> Self {
        let mut next = self.clone();
        next.todos.retain(|todo| !todo.completed);
        next.refresh_summary();
        next
    }
}

fn non_empty_title(title: &str) -> Result<String, BoxError> {
    let title = title.trim();
    if title.is_empty() {
        Err("a todo needs a non-empty string title".into())
    } else {
        Ok(title.to_owned())
    }
}
