// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.prompt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "prompt"))]
    pub fn prompt(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Window.prompt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "prompt"))]
    pub fn prompt_with_message(&self, message: &str) -> Option<String> {
        let _ = message;
        match self.absent {}
    }

    /// `Window.prompt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "prompt"))]
    pub fn prompt_with_message_and_default(&self, message: &str, default: &str) -> Option<String> {
        let _ = (message, default);
        match self.absent {}
    }

    /// `Window.print`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "print"))]
    pub fn print(&self) {
        match self.absent {}
    }

    /// `Window.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any_and_str(
        &self,
        message: &JsValue,
        target_origin: &str,
    ) -> Result<(), JsError> {
        let _ = (message, target_origin);
        match self.absent {}
    }

    /// `Window.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any_and_str_and_object_sequence(
        &self,
        message: &JsValue,
        target_origin: &str,
        transfer: &[JsValue],
    ) -> Result<(), JsError> {
        let _ = (message, target_origin, transfer);
        match self.absent {}
    }

    /// `Window.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any(&self, message: &JsValue) -> Result<(), JsError> {
        let _ = message;
        match self.absent {}
    }

    /// `Window.postMessage`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "postMessage", throws))]
    pub fn post_message_with_any_and_window_post_message_options(
        &self,
        message: &JsValue,
        options: &WindowPostMessageOptions,
    ) -> Result<(), JsError> {
        let _ = (message, options);
        match self.absent {}
    }

    /// `Window.captureEvents`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.captureEvents`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "captureEvents"))]
    pub fn capture_events(&self) {
        match self.absent {}
    }

    /// `Window.releaseEvents`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Window.releaseEvents`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "releaseEvents"))]
    pub fn release_events(&self) {
        match self.absent {}
    }
}

impl Window {
    /// `Window.external`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Window.external`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "external", throws))]
    pub fn external(
        &self,
        feature: crate::web::sys::features::WindowExternal,
    ) -> Result<External, JsError> {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onauxclick`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onauxclick"))]
    pub fn onauxclick(&self, feature: crate::web::sys::features::WindowOnauxclick) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onauxclick`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onauxclick"))]
    pub fn set_onauxclick(
        &self,
        feature: crate::web::sys::features::WindowOnauxclick,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Window.onbeforeinput`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onbeforeinput"))]
    pub fn onbeforeinput(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onbeforeinput`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onbeforeinput"))]
    pub fn set_onbeforeinput(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onbeforematch`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.beforematch_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onbeforematch"))]
    pub fn onbeforematch(
        &self,
        feature: crate::web::sys::features::WindowOnbeforematch,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onbeforematch`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.beforematch_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onbeforematch"))]
    pub fn set_onbeforematch(
        &self,
        feature: crate::web::sys::features::WindowOnbeforematch,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Window.onblur`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onblur"))]
    pub fn onblur(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onblur`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onblur"))]
    pub fn set_onblur(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onclick`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onclick"))]
    pub fn onclick(&self) -> JsValue {
        match self.absent {}
    }
}
