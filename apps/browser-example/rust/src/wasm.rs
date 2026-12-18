//! Browser worker exports for the browser shell.
//!
//! The application worker mounts one instance per worker thread. Mount futures
//! never yield: child templates are ready immediately, so `block_on` completes
//! without an executor. Calls are serialized by the worker's message queue, so
//! the instance borrow may cross `await`.

use std::cell::RefCell;
use std::fmt::Display;
use std::rc::Rc;

use a2ui::RendererToAgentMessage;
use futures::executor::block_on;
use wasm_bindgen::prelude::*;

use crate::ShellInstance;
use crate::app::mount;
use crate::browser::SURFACE_ID;

thread_local! {
    static APPLICATION: Rc<RefCell<Option<ShellInstance>>> = Rc::new(RefCell::new(None));
}

/// Mount the shell once and return the initial surface messages.
#[wasm_bindgen]
pub fn initial_messages(surface_id: &str) -> Result<String, JsValue> {
    APPLICATION.with(|application| {
        let mut application = application.borrow_mut();
        if application.is_none() {
            let surface_id = if surface_id.is_empty() {
                SURFACE_ID
            } else {
                surface_id
            };
            let (instance, _app, _inline) = block_on(mount(surface_id)).map_err(js_error)?;
            *application = Some(instance);
        }
        let instance = application.as_ref().expect("mounted above");
        to_json(&instance.initial_output().messages)
    })
}

/// Return the standard catalog documents for connection bootstrap.
#[wasm_bindgen]
pub fn catalog_documents() -> Result<String, JsValue> {
    to_json(&crate::app::catalog_documents())
}

/// Return the current surface as fresh mount messages for a new port.
#[wasm_bindgen]
pub fn snapshot_messages() -> Result<String, JsValue> {
    APPLICATION.with(|application| {
        let application = application.borrow();
        let instance = application
            .as_ref()
            .ok_or_else(|| JsValue::from_str("application is not mounted"))?;
        let snapshot = instance.snapshot().map_err(js_error)?;
        to_json(&snapshot.messages)
    })
}

/// Handle one standard renderer-to-agent message and return the updates.
#[wasm_bindgen]
pub async fn handle_message(input: &str) -> Result<String, JsValue> {
    let message: RendererToAgentMessage = serde_json::from_str(input).map_err(js_error)?;
    let application = APPLICATION.with(Rc::clone);
    let mut application = application.borrow_mut();
    let instance = application
        .as_mut()
        .ok_or_else(|| JsValue::from_str("application is not mounted"))?;
    let messages = instance.handle_message(&message).await.map_err(js_error)?;
    to_json(&messages)
}

fn to_json(value: &impl serde::Serialize) -> Result<String, JsValue> {
    serde_json::to_string(value).map_err(js_error)
}

fn js_error(error: impl Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}
