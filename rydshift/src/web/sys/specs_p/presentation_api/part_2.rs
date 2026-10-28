// What `presentation-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PresentationConnection {
    /// `PresentationConnection.id`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.id`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "id"))]
    pub fn id(&self) -> String {
        match self.absent {}
    }

    /// `PresentationConnection.url`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.url`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "url"))]
    pub fn url(&self, feature: crate::web::sys::features::PresentationConnectionUrl) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `PresentationConnection.state`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.state`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> PresentationConnectionState {
        match self.absent {}
    }

    /// `PresentationConnection.close`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.close`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "close", throws))]
    pub fn close(
        &self,
        feature: crate::web::sys::features::PresentationConnectionClose,
    ) -> Result<(), JsError> {
        let _ = feature;
        match self.absent {}
    }

    /// `PresentationConnection.terminate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.terminate`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "terminate", throws))]
    pub fn terminate(
        &self,
        feature: crate::web::sys::features::PresentationConnectionTerminate,
    ) -> Result<(), JsError> {
        let _ = feature;
        match self.absent {}
    }

    /// `PresentationConnection.onconnect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.connect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onconnect"))]
    pub fn onconnect(
        &self,
        feature: crate::web::sys::features::PresentationConnectionOnconnect,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `PresentationConnection.onconnect`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.connect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onconnect"))]
    pub fn set_onconnect(
        &self,
        feature: crate::web::sys::features::PresentationConnectionOnconnect,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `PresentationConnection.onclose`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.close_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onclose"))]
    pub fn onclose(
        &self,
        feature: crate::web::sys::features::PresentationConnectionOnclose,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `PresentationConnection.onclose`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.close_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onclose"))]
    pub fn set_onclose(
        &self,
        feature: crate::web::sys::features::PresentationConnectionOnclose,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `PresentationConnection.onterminate`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.terminate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onterminate"))]
    pub fn onterminate(
        &self,
        feature: crate::web::sys::features::PresentationConnectionOnterminate,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }
}

impl PresentationConnection {
    /// `PresentationConnection.onterminate`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.terminate_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onterminate"))]
    pub fn set_onterminate(
        &self,
        feature: crate::web::sys::features::PresentationConnectionOnterminate,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `PresentationConnection.binaryType`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.binaryType`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "binaryType"))]
    pub fn binary_type(&self) -> BinaryType {
        match self.absent {}
    }

    /// `PresentationConnection.binaryType`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.binaryType`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "binaryType"))]
    pub fn set_binary_type(&self, value: BinaryType) {
        let _ = value;
        match self.absent {}
    }

    /// `PresentationConnection.onmessage`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.message_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onmessage"))]
    pub fn onmessage(&self) -> JsValue {
        match self.absent {}
    }

    /// `PresentationConnection.onmessage`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.message_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onmessage"))]
    pub fn set_onmessage(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `PresentationConnection.send`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.send`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "send", throws))]
    pub fn send_with_str(&self, message: &str) -> Result<(), JsError> {
        let _ = message;
        match self.absent {}
    }

    /// `PresentationConnection.send`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.send`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "send", throws))]
    pub fn send_with_blob(&self, data: &Blob) -> Result<(), JsError> {
        let _ = data;
        match self.absent {}
    }

    /// `PresentationConnection.send`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.send`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "send", throws))]
    pub fn send_with_array_buffer(&self, data: &JsValue) -> Result<(), JsError> {
        let _ = data;
        match self.absent {}
    }

    /// `PresentationConnection.send`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.send`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "send", throws))]
    pub fn send_with_array_buffer_view(&self, data: &[u8]) -> Result<(), JsError> {
        let _ = data;
        match self.absent {}
    }
}
