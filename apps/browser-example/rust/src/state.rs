use sdui::A2uiData;
use serde::Serialize;

#[derive(A2uiData, Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Filter {
    pub all: bool,
    pub active: bool,
    pub completed: bool,
}

impl Filter {
    #[must_use]
    pub const fn all() -> Self {
        Self {
            all: true,
            active: false,
            completed: false,
        }
    }

    #[must_use]
    pub const fn active() -> Self {
        Self {
            all: false,
            active: true,
            completed: false,
        }
    }

    #[must_use]
    pub const fn completed() -> Self {
        Self {
            all: false,
            active: false,
            completed: true,
        }
    }
}

impl Default for Filter {
    fn default() -> Self {
        Self::all()
    }
}

#[derive(A2uiData, Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub completed: bool,
}

#[derive(A2uiData, Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub remaining: usize,
    pub completed: usize,
    pub has_todos: bool,
    pub has_active: bool,
    pub has_completed: bool,
}

impl Summary {
    fn from_todos(todos: &[Todo]) -> Self {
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

#[derive(A2uiData, Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gallery {
    pub text: String,
    pub accepted: bool,
    pub choices: Vec<String>,
    pub amount: u64,
    pub count: u64,
    pub timestamp: String,
    pub image_url: String,
    pub modal_openings: u64,
}

impl Default for Gallery {
    fn default() -> Self {
        Self {
            text: "svelte@example.com".to_owned(),
            accepted: true,
            choices: vec!["svelte".to_owned()],
            amount: 50,
            count: 2,
            timestamp: "2026-11-28T14:30:00Z".to_owned(),
            image_url: "/gallery.svg".to_owned(),
            modal_openings: 0,
        }
    }
}

#[derive(A2uiData, Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodoApp {
    pub draft: String,
    pub todos: Vec<Todo>,
    pub filter: Filter,
    pub next_id: u64,
    pub summary: Summary,
    pub gallery: Gallery,
    pub gallery_visible: bool,
}

impl Default for TodoApp {
    fn default() -> Self {
        Self {
            draft: String::new(),
            todos: Vec::new(),
            filter: Filter::default(),
            next_id: 1,
            summary: Summary::default(),
            gallery: Gallery::default(),
            gallery_visible: false,
        }
    }
}

impl TodoApp {
    pub(crate) fn refresh_summary(&mut self) {
        self.summary = Summary::from_todos(&self.todos);
    }
}
