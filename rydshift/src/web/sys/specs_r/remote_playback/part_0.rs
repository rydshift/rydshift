// What `remote-playback` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlMediaElement {
    /// `HTMLMediaElement.remote`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.remote`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "remote"))]
    pub fn remote(
        &self,
        feature: crate::web::sys::features::HtmlMediaElementRemote,
    ) -> RemotePlayback {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMediaElement.disableRemotePlayback`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.disableRemotePlayback`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "disableRemotePlayback"))]
    pub fn disable_remote_playback(
        &self,
        feature: crate::web::sys::features::HtmlMediaElementDisableRemotePlayback,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMediaElement.disableRemotePlayback`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.disableRemotePlayback`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "disableRemotePlayback"))]
    pub fn set_disable_remote_playback(
        &self,
        feature: crate::web::sys::features::HtmlMediaElementDisableRemotePlayback,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `RemotePlayback`: [MDN](https://developer.mozilla.org/docs/Web/API/RemotePlayback).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "RemotePlayback"))]
pub struct RemotePlayback {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for RemotePlayback {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for RemotePlayback {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RemotePlayback {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RemotePlayback {}

impl Handle for RemotePlayback {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RemotePlayback {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "RemotePlayback"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RemotePlayback {
    /// `RemotePlayback.watchAvailability`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback.watchAvailability`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "watchAvailability", throws, promise)
    )]
    pub fn watch_availability(&self, callback: &JsFunction) -> Promised<Result<i32, JsError>> {
        let _ = callback;
        match self.absent {}
    }

    /// `RemotePlayback.cancelWatchAvailability`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback.cancelWatchAvailability`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "cancelWatchAvailability", throws, promise)
    )]
    pub fn cancel_watch_availability(
        &self,
    ) -> Promised<Result<(), RemotePlaybackCancelWatchAvailabilityError>> {
        match self.absent {}
    }

    /// `RemotePlayback.cancelWatchAvailability`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback.cancelWatchAvailability`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "cancelWatchAvailability", throws, promise)
    )]
    pub fn cancel_watch_availability_with_id(
        &self,
        id: i32,
    ) -> Promised<Result<(), RemotePlaybackCancelWatchAvailabilityError>> {
        let _ = id;
        match self.absent {}
    }

    /// `RemotePlayback.state`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback.state`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "state"))]
    pub fn state(&self) -> RemotePlaybackState {
        match self.absent {}
    }

    /// `RemotePlayback.onconnecting`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback.connecting_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onconnecting"))]
    pub fn onconnecting(&self) -> JsValue {
        match self.absent {}
    }

    /// `RemotePlayback.onconnecting`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback.connecting_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onconnecting"))]
    pub fn set_onconnecting(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RemotePlayback.onconnect`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback.connect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onconnect"))]
    pub fn onconnect(&self) -> JsValue {
        match self.absent {}
    }

    /// `RemotePlayback.onconnect`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback.connect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onconnect"))]
    pub fn set_onconnect(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `RemotePlayback.ondisconnect`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback.disconnect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondisconnect"))]
    pub fn ondisconnect(&self) -> JsValue {
        match self.absent {}
    }

    /// `RemotePlayback.ondisconnect`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback.disconnect_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondisconnect"))]
    pub fn set_ondisconnect(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
