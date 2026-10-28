// What `media-source` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SourceBufferList {
    /// `SourceBufferList.length`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBufferList.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self, feature: crate::web::sys::features::SourceBufferListLength) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBufferList.onaddsourcebuffer`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBufferList.addsourcebuffer_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onaddsourcebuffer"))]
    pub fn onaddsourcebuffer(
        &self,
        feature: crate::web::sys::features::SourceBufferListOnaddsourcebuffer,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBufferList.onaddsourcebuffer`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBufferList.addsourcebuffer_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onaddsourcebuffer"))]
    pub fn set_onaddsourcebuffer(
        &self,
        feature: crate::web::sys::features::SourceBufferListOnaddsourcebuffer,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SourceBufferList.onremovesourcebuffer`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBufferList.removesourcebuffer_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onremovesourcebuffer"))]
    pub fn onremovesourcebuffer(
        &self,
        feature: crate::web::sys::features::SourceBufferListOnremovesourcebuffer,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SourceBufferList.onremovesourcebuffer`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SourceBufferList.removesourcebuffer_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onremovesourcebuffer"))]
    pub fn set_onremovesourcebuffer(
        &self,
        feature: crate::web::sys::features::SourceBufferListOnremovesourcebuffer,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `ManagedMediaSource`: [MDN](https://developer.mozilla.org/docs/Web/API/ManagedMediaSource).
/// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedMediaSource`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ManagedMediaSource"))]
pub struct ManagedMediaSource {
    pub(in crate::web::sys) parent: MediaSource,
}

impl std::ops::Deref for ManagedMediaSource {
    type Target = MediaSource;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &MediaSource {
        &self.parent
    }
}

impl Clone for ManagedMediaSource {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for ManagedMediaSource {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for ManagedMediaSource {}

impl Handle for ManagedMediaSource {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for ManagedMediaSource {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "ManagedMediaSource"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl ManagedMediaSource {
    /// `new ManagedMediaSource(..)`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedMediaSource.ManagedMediaSource`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "ManagedMediaSource"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::ManagedMediaSource,
    ) -> ManagedMediaSource {
        let _ = feature;
        match scope.absent {}
    }

    /// `ManagedMediaSource.streaming`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedMediaSource.streaming`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "streaming"))]
    pub fn streaming(&self) -> bool {
        match self.absent {}
    }

    /// `ManagedMediaSource.onstartstreaming`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedMediaSource.startstreaming_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onstartstreaming"))]
    pub fn onstartstreaming(&self) -> JsValue {
        match self.absent {}
    }

    /// `ManagedMediaSource.onstartstreaming`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedMediaSource.startstreaming_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onstartstreaming"))]
    pub fn set_onstartstreaming(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `ManagedMediaSource.onendstreaming`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedMediaSource.endstreaming_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onendstreaming"))]
    pub fn onendstreaming(&self) -> JsValue {
        match self.absent {}
    }

    /// `ManagedMediaSource.onendstreaming`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.ManagedMediaSource.endstreaming_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onendstreaming"))]
    pub fn set_onendstreaming(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
