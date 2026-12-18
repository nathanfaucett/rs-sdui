//! The browser shell state and its typed data-model paths.

use reactive_ui::{Paths, write_path};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// One browser instance.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize, Paths)]
#[serde(rename_all = "camelCase")]
pub struct BrowserInstance {
    /// The instance ID. Host and list rows are keyed by it.
    pub id: String,
    /// The selected transport backend.
    pub backend: String,
    /// The shared session ID.
    pub session: String,
    /// Whether the remote connection is online.
    pub online: bool,
    /// The last observed remote status.
    pub status: String,
}

impl BrowserInstance {
    /// One new instance that runs on the WASM worker.
    #[must_use]
    pub fn new(id: u64) -> Self {
        Self {
            id: id.to_string(),
            backend: "worker".to_owned(),
            session: "browser-example".to_owned(),
            online: true,
            status: "offline".to_owned(),
        }
    }
}

/// The whole shell state.
///
/// Field names shape the data-model paths the view binds against, and
/// `next_id` stays out of the data model.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize, Paths)]
#[serde(rename_all = "camelCase")]
pub struct BrowserApp {
    /// Every mounted browser instance.
    pub instances: Vec<BrowserInstance>,
    /// The next instance ID.
    #[paths(skip)]
    pub next_id: u64,
}

impl Default for BrowserApp {
    fn default() -> Self {
        Self {
            instances: vec![BrowserInstance::new(1), BrowserInstance::new(2)],
            next_id: 3,
        }
    }
}

impl BrowserApp {
    /// Project the live state into the data model the view binds against.
    ///
    /// Function calls resolve their `@path` arguments against this projection,
    /// so the view and the resolver share one definition of every path. The
    /// projection writes at typed paths, so no data-model key is written by
    /// hand.
    #[must_use]
    pub fn data_model(&self) -> Value {
        let mut model = Value::Object(serde_json::Map::new());
        for instance in &self.instances {
            let paths = Self::paths().instances(&instance.id);
            write_path(&mut model, &paths.id(), json!(instance.id));
            write_path(&mut model, &paths.backend(), json!(instance.backend));
            write_path(&mut model, &paths.session(), json!(instance.session));
            write_path(&mut model, &paths.online(), json!(instance.online));
            write_path(&mut model, &paths.status(), json!(instance.status));
        }
        model
    }

    /// Adds one instance.
    ///
    /// # Errors
    ///
    /// Returns an error when the instance ID space is exhausted.
    pub fn add_instance(&self) -> Result<Self, String> {
        let next_id = self
            .next_id
            .checked_add(1)
            .ok_or_else(|| "browser instance ID space exhausted".to_owned())?;
        let mut next = self.clone();
        next.instances.push(BrowserInstance::new(self.next_id));
        next.next_id = next_id;
        Ok(next)
    }

    /// Removes one instance.
    ///
    /// # Errors
    ///
    /// Returns an error when the instance no longer exists.
    pub fn remove_instance(&self, id: &str) -> Result<Self, String> {
        if !self.instances.iter().any(|instance| instance.id == id) {
            return Err(format!("browser instance {id} no longer exists"));
        }
        let mut next = self.clone();
        next.instances.retain(|instance| instance.id != id);
        Ok(next)
    }

    /// Changes one instance in place.
    ///
    /// # Errors
    ///
    /// Returns an error when the instance no longer exists.
    pub fn update_instance(
        &self,
        id: &str,
        update: impl FnOnce(&mut BrowserInstance),
    ) -> Result<Self, String> {
        let mut next = self.clone();
        let instance = next
            .instances
            .iter_mut()
            .find(|instance| instance.id == id)
            .ok_or_else(|| format!("browser instance {id} no longer exists"))?;
        update(instance);
        Ok(next)
    }
}
