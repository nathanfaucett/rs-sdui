use a2ui::{Component, DynamicBoolean, DynamicString};

use crate::{
    Element,
    app::{
        APPLICATION_HOST_CATALOG_ID,
        host::{APPLICATION_HOST_CATALOG_DOCUMENT, APPLICATION_HOST_COMPONENT},
    },
};

/// Declares an application executed by an independent remote processor.
///
/// The declaration owns no local Rust state or handlers. Transport selection is
/// resolved by the generic host through its registered backend factories.
#[derive(Clone, Debug)]
#[must_use]
pub struct RemoteApplication {
    application: DynamicString,
    backend: DynamicString,
    session: DynamicString,
    online: DynamicBoolean,
    status_id: Option<DynamicString>,
    #[cfg(feature = "function")]
    status: Option<crate::Action>,
}

impl RemoteApplication {
    /// Starts a remote declaration with an application key and backend key.
    pub fn new(application: impl Into<DynamicString>, backend: impl Into<DynamicString>) -> Self {
        Self {
            application: application.into(),
            backend: backend.into(),
            session: DynamicString::Literal("default".to_owned()),
            online: DynamicBoolean::Literal(true),
            status_id: None,
            #[cfg(feature = "function")]
            status: None,
        }
    }

    /// Sets the transport session identity from a literal or typed string path.
    pub fn session(mut self, session: impl Into<DynamicString>) -> Self {
        self.session = session.into();
        self
    }

    /// Sets desired connectivity from a literal or typed Boolean path.
    pub fn online(mut self, online: impl Into<DynamicBoolean>) -> Self {
        self.online = online.into();
        self
    }

    /// Includes a typed application-instance identity in observed status calls.
    pub fn status_id(mut self, status_id: impl Into<DynamicString>) -> Self {
        self.status_id = Some(status_id.into());
        self
    }

    /// Declares the standard parent command that receives observed status.
    ///
    /// The host replaces the `status` argument with the current status and
    /// emits an ordinary surface-addressed agent function call.
    ///
    /// # Panics
    ///
    /// Panics when the supplied action is not an agent function call.
    #[cfg(feature = "function")]
    pub fn on_status(mut self, call: impl Into<crate::Action>) -> Self {
        let action = call.into();
        assert!(
            matches!(&action.wire, a2ui::Action::FunctionCall(_)),
            "remote status must use an agent function call"
        );
        self.status = Some(action);
        self
    }

    /// Places the remote application in an independent processor and renders
    /// the canonical surface with the supplied ID through `ApplicationHost`.
    pub fn embed(self, target_surface_id: impl Into<DynamicString>) -> Element {
        let mut element = Element::new(Component::new("", APPLICATION_HOST_COMPONENT))
            .catalog_document(APPLICATION_HOST_CATALOG_DOCUMENT)
            .property("@catalogId", APPLICATION_HOST_CATALOG_ID)
            .property("application", self.application)
            .property("backend", self.backend)
            .property("session", self.session)
            .property("online", self.online)
            .property("targetSurfaceId", target_surface_id.into());
        if let Some(status_id) = self.status_id {
            element = element.property("statusId", status_id);
        }
        #[cfg(feature = "function")]
        if let Some(status) = self.status {
            element = element.command_function("statusCall", status);
        }
        element
    }
}
