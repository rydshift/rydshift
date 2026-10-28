// What `media-source` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SourceBuffer {
    /// `SourceBuffer.onerror`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.error_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(
        &self,
        feature: crate::web::sys::features::SourceBufferOnerror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SourceBuffer.onabort`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.abort_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onabort"))]
    pub fn onabort(&self, feature: crate::web::sys::features::SourceBufferOnabort) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBuffer.onabort`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.abort_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onabort"))]
    pub fn set_onabort(
        &self,
        feature: crate::web::sys::features::SourceBufferOnabort,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SourceBuffer.appendBuffer`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.appendBuffer`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "appendBuffer"))]
    pub fn append_buffer(
        &self,
        feature: crate::web::sys::features::SourceBufferAppendBuffer,
        data: &[u8],
    ) {
        let _ = (feature, data);
        match self.absent {}
    }

    /// `SourceBuffer.abort`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.abort`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "abort", throws))]
    pub fn abort(&self) -> Result<(), SourceBufferAbortError> {
        match self.absent {}
    }

    /// `SourceBuffer.changeType`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.changeType`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "changeType", throws))]
    pub fn change_type(
        &self,
        feature: crate::web::sys::features::SourceBufferChangeType,
        type_: &str,
    ) -> Result<(), SourceBufferChangeTypeError> {
        let _ = (feature, type_);
        match self.absent {}
    }

    /// `SourceBuffer.remove`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBuffer.remove`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "remove", throws))]
    pub fn remove(
        &self,
        feature: crate::web::sys::features::SourceBufferRemove,
        start: f64,
        end: f64,
    ) -> Result<(), SourceBufferRemoveError> {
        let _ = (feature, start, end);
        match self.absent {}
    }
}

/// `SourceBufferList`: [MDN](https://developer.mozilla.org/docs/Web/API/SourceBufferList).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBufferList`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "SourceBufferList"))]
pub struct SourceBufferList {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for SourceBufferList {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for SourceBufferList {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for SourceBufferList {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for SourceBufferList {}

impl Handle for SourceBufferList {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for SourceBufferList {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "SourceBufferList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
