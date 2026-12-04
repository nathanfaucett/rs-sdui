use std::{cell::RefCell, fmt::Display, rc::Rc};

use crate::{Application, MountedApplication};
use a2ui::RendererToAgentMessage;
use serde::Serialize;
use wasm_bindgen::JsValue;

#[derive(Debug)]
enum LocalApplication<S> {
    Unmounted(Application<S>),
    Mounted(MountedApplication<S>),
}

/// Owns one local application behind the borrow rules required by browser calls.
#[derive(Debug)]
pub struct WasmApplication<S> {
    application: Rc<RefCell<Option<LocalApplication<S>>>>,
}

impl<S> WasmApplication<S> {
    #[must_use]
    pub fn new(application: Application<S>) -> Self {
        Self {
            application: Rc::new(RefCell::new(Some(LocalApplication::Unmounted(application)))),
        }
    }
}

impl<S> Clone for WasmApplication<S> {
    fn clone(&self) -> Self {
        Self {
            application: Rc::clone(&self.application),
        }
    }
}

impl<S: Serialize + 'static> WasmApplication<S> {
    /// Mounts the application and serializes its initial standard A2UI messages.
    ///
    /// # Errors
    ///
    /// Returns an error for concurrent borrows, invalid mount, or JSON serialization.
    pub fn initial_messages(&self, surface_id: &str) -> Result<String, JsValue> {
        let mut slot = self.application.try_borrow_mut().map_err(js_error)?;
        let application = slot
            .take()
            .ok_or_else(|| js_error("the local application is unavailable"))?;
        match application {
            LocalApplication::Unmounted(application) => {
                let (mounted, messages) = application.mount(surface_id).map_err(js_error)?;
                *slot = Some(LocalApplication::Mounted(mounted));
                serde_json::to_string(&messages).map_err(js_error)
            }
            mounted @ LocalApplication::Mounted(_) => {
                *slot = Some(mounted);
                Err(js_error("the local application is already mounted"))
            }
        }
    }

    /// Serializes the standard catalog documents collected from the mounted view.
    ///
    /// # Errors
    ///
    /// Returns an error for concurrent borrows, an unmounted application, or JSON serialization.
    pub fn catalog_documents(&self) -> Result<String, JsValue> {
        let slot = self.application.try_borrow().map_err(js_error)?;
        let Some(LocalApplication::Mounted(application)) = slot.as_ref() else {
            return Err(js_error("the local application is not mounted"));
        };
        serde_json::to_string(application.catalog_documents()).map_err(js_error)
    }

    /// Serializes a complete surface snapshot for a newly connected renderer.
    ///
    /// # Errors
    ///
    /// Returns an error for concurrent borrows, an unmounted application, or JSON serialization.
    pub fn snapshot_messages(&self) -> Result<String, JsValue> {
        let slot = self.application.try_borrow().map_err(js_error)?;
        let Some(LocalApplication::Mounted(application)) = slot.as_ref() else {
            return Err(js_error("the local application is not mounted"));
        };
        serde_json::to_string(&[application.snapshot()]).map_err(js_error)
    }

    /// Decodes one standard renderer message and serializes its standard A2UI updates.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid input, concurrent actions, failed transitions, or serialization.
    #[allow(
        clippy::await_holding_refcell_ref,
        clippy::future_not_send,
        reason = "local WASM is single-threaded; the borrow rejects re-entrant actions until completion"
    )]
    pub async fn handle_message(&self, input: &str) -> Result<String, JsValue> {
        let message = decode_message(input).map_err(js_error)?;
        let application = Rc::clone(&self.application);
        let mut slot = application.try_borrow_mut().map_err(js_error)?;
        let Some(LocalApplication::Mounted(application)) = slot.as_mut() else {
            return Err(js_error("the local application is not mounted"));
        };
        let messages = application
            .handle_message(message)
            .await
            .map_err(js_error)?;
        serde_json::to_string(&messages).map_err(js_error)
    }
}

fn decode_message(input: &str) -> Result<RendererToAgentMessage, String> {
    serde_json::from_str(input).map_err(|error| format!("invalid A2UI JSON: {error}"))
}

fn js_error(error: impl Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}
