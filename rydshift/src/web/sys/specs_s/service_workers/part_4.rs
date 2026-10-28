// What `service-workers` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Client {
    /// `Client.url`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self) -> String {
        match self.absent {}
    }

    /// `Client.frameType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "frameType"))]
    pub fn frame_type(&self) -> FrameType {
        match self.absent {}
    }

    /// `Client.id`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `Client.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self) -> ClientType {
        match self.absent {}
    }

    /// `Client.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any_and_object_sequence(
        &self,
        message: &JsValue,
        transfer: &[JsValue],
    ) -> Result<(), DataCloneError> {
        let _ = (message, transfer);
        match self.absent {}
    }

    /// `Client.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any(&self, message: &JsValue) -> Result<(), DataCloneError> {
        let _ = message;
        match self.absent {}
    }

    /// `Client.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any_and_structured_serialize_options(
        &self,
        message: &JsValue,
        options: &StructuredSerializeOptions,
    ) -> Result<(), DataCloneError> {
        let _ = (message, options);
        match self.absent {}
    }
}

/// `WindowClient`: [MDN](https://developer.mozilla.org/docs/Web/API/WindowClient).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WindowClient"))]
pub struct WindowClient {
    pub(in crate::web::sys) parent: Client,
}

impl std::ops::Deref for WindowClient {
    type Target = Client;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &Client {
        &self.parent
    }
}

impl Clone for WindowClient {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WindowClient {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WindowClient {}

impl Handle for WindowClient {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WindowClient {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WindowClient"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WindowClient {
    /// `WindowClient.visibilityState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "visibilityState"))]
    pub fn visibility_state(&self) -> DocumentVisibilityState {
        match self.absent {}
    }

    /// `WindowClient.focused`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "focused"))]
    pub fn focused(&self) -> bool {
        match self.absent {}
    }

    /// `WindowClient.ancestorOrigins`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.WindowClient.ancestorOrigins`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ancestorOrigins"))]
    pub fn ancestor_origins(
        &self,
        feature: crate::web::sys::features::WindowClientAncestorOrigins,
    ) -> Vec<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `WindowClient.focus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "focus", throws, promise))]
    pub fn focus(&self) -> Promised<Result<WindowClient, JsError>> {
        match self.absent {}
    }

    /// `WindowClient.navigate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "navigate", throws, promise))]
    pub fn navigate(&self, url: &str) -> Promised<Result<Option<WindowClient>, JsError>> {
        let _ = url;
        match self.absent {}
    }
}

/// `Clients`: [MDN](https://developer.mozilla.org/docs/Web/API/Clients).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Clients"))]
pub struct Clients {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for Clients {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Clients {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Clients {}

impl Handle for Clients {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Clients {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Clients"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
