// What `media-source` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SourceBuffer {
    /// `SourceBuffer.appendWindowStart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.appendWindowStart`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "appendWindowStart", throws))]
    pub fn set_append_window_start(
        &self,
        feature: crate::web::sys::features::SourceBufferAppendWindowStart,
        value: f64,
    ) -> Result<(), SourceBufferSetAppendWindowStartError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SourceBuffer.appendWindowEnd`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.appendWindowEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "appendWindowEnd"))]
    pub fn append_window_end(
        &self,
        feature: crate::web::sys::features::SourceBufferAppendWindowEnd,
    ) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.appendWindowEnd`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.appendWindowEnd`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "appendWindowEnd", throws))]
    pub fn set_append_window_end(
        &self,
        feature: crate::web::sys::features::SourceBufferAppendWindowEnd,
        value: f64,
    ) -> Result<(), SourceBufferSetAppendWindowEndError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SourceBuffer.onupdatestart`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.updatestart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onupdatestart"))]
    pub fn onupdatestart(
        &self,
        feature: crate::web::sys::features::SourceBufferOnupdatestart,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.onupdatestart`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.updatestart_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onupdatestart"))]
    pub fn set_onupdatestart(
        &self,
        feature: crate::web::sys::features::SourceBufferOnupdatestart,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SourceBuffer.onupdate`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.update_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onupdate"))]
    pub fn onupdate(&self, feature: crate::web::sys::features::SourceBufferOnupdate) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.onupdate`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.update_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onupdate"))]
    pub fn set_onupdate(
        &self,
        feature: crate::web::sys::features::SourceBufferOnupdate,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SourceBuffer.onupdateend`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.updateend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onupdateend"))]
    pub fn onupdateend(
        &self,
        feature: crate::web::sys::features::SourceBufferOnupdateend,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.onupdateend`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.updateend_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onupdateend"))]
    pub fn set_onupdateend(
        &self,
        feature: crate::web::sys::features::SourceBufferOnupdateend,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SourceBuffer.onerror`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self, feature: crate::web::sys::features::SourceBufferOnerror) -> JsValue {
        let _ = feature;
        match self.absent {}
    }
}
