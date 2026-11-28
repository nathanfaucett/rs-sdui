use sdui::A2uiData;
use serde::Serialize;

#[derive(A2uiData, Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Filter {
    #[default]
    All,
    Active,
    Completed,
}

impl Filter {
    #[must_use]
    pub const fn includes(self, todo: &Todo) -> bool {
        match self {
            Self::All => true,
            Self::Active => !todo.completed,
            Self::Completed => todo.completed,
        }
    }
}

#[derive(A2uiData, Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Todo {
    pub id: u64,
    pub title: String,
    pub completed: bool,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gallery: Option<Gallery>,
}

impl Default for TodoApp {
    fn default() -> Self {
        Self {
            draft: String::new(),
            todos: Vec::new(),
            filter: Filter::All,
            next_id: 1,
            gallery: None,
        }
    }
}

impl TodoApp {
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.todos.iter().filter(|todo| !todo.completed).count()
    }
}
