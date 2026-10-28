// What `mst-content-hint` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MediaStreamTrack {
    /// `MediaStreamTrack.contentHint`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.contentHint`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "contentHint"))]
    pub fn content_hint(
        &self,
        feature: crate::web::sys::features::MediaStreamTrackContentHint,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `MediaStreamTrack.contentHint`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MediaStreamTrack.contentHint`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "contentHint"))]
    pub fn set_content_hint(
        &self,
        feature: crate::web::sys::features::MediaStreamTrackContentHint,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// The enumeration `RTCDegradationPreference`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RtcDegradationPreference {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "maintain-framerate"))]
    MaintainFramerate,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "maintain-resolution"))]
    MaintainResolution,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "balanced"))]
    Balanced,
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(value = "maintain-framerate-and-resolution")
    )]
    MaintainFramerateAndResolution(
        crate::web::sys::features::RtcDegradationPreferenceMaintainFramerateAndResolution,
    ),
}
