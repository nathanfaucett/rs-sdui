//! The browser shell state and its typed data-model paths.

use a2ui::DataPath;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// One browser instance.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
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

    /// This instance projected into the data model.
    #[must_use]
    pub fn data_model(&self) -> Value {
        json!({
            "id": self.id,
            "backend": self.backend,
            "session": self.session,
            "online": self.online,
            "status": self.status,
        })
    }
}

/// The whole shell state.
#[derive(Clone, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrowserApp {
    /// Every mounted browser instance.
    pub instances: Vec<BrowserInstance>,
    /// The next instance ID.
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
    /// Typed paths into the shell data model.
    #[must_use]
    pub const fn paths() -> BrowserPaths {
        BrowserPaths
    }

    /// Project the live state into the data model the view binds against.
    ///
    /// Function calls resolve their `@path` arguments against this projection,
    /// so the view and the resolver share one definition of every path.
    #[must_use]
    pub fn data_model(&self) -> Value {
        let instances = self
            .instances
            .iter()
            .map(|instance| (instance.id.clone(), instance.data_model()))
            .collect::<serde_json::Map<_, _>>();
        json!({ "instances": instances })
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

/// Typed paths into the browser shell data model.
///
/// The view and the function resolver use these accessors instead of path
/// strings, so a rename of the data model has one place to change.
#[derive(Clone, Copy, Debug, Default)]
pub struct BrowserPaths;

/// Typed paths below one instance ID.
#[derive(Clone, Debug)]
pub struct BrowserInstancePaths(DataPath);

impl BrowserPaths {
    /// The instance map.
    #[must_use]
    pub fn instances(self) -> DataPath {
        DataPath::root().segment("instances")
    }

    /// Paths below one instance ID.
    #[must_use]
    pub fn instance(self, id: &str) -> BrowserInstancePaths {
        BrowserInstancePaths(self.instances().segment(id))
    }
}

impl BrowserInstancePaths {
    /// The instance ID.
    #[must_use]
    pub fn id(&self) -> DataPath {
        self.0.clone().segment("id")
    }

    /// The selected transport backend.
    #[must_use]
    pub fn backend(&self) -> DataPath {
        self.0.clone().segment("backend")
    }

    /// The shared session ID.
    #[must_use]
    pub fn session(&self) -> DataPath {
        self.0.clone().segment("session")
    }

    /// Whether the remote connection is online.
    #[must_use]
    pub fn online(&self) -> DataPath {
        self.0.clone().segment("online")
    }

    /// The last observed remote status.
    #[must_use]
    pub fn status(&self) -> DataPath {
        self.0.clone().segment("status")
    }
}
