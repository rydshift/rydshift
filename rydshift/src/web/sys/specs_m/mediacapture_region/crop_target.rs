// What `mediacapture-region` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CropTarget`: [MDN](https://developer.mozilla.org/docs/Web/API/CropTarget).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CropTarget`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CropTarget"))]
pub struct CropTarget {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CropTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CropTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CropTarget {}

impl Handle for CropTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CropTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CropTarget"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CropTarget {
    /// `CropTarget.fromElement`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CropTarget.fromElement_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "CropTarget.fromElement", throws, promise)
    )]
    pub fn from_element(
        scope: &Global,
        feature: crate::web::sys::features::CropTarget,
        element: &Element,
    ) -> Promised<Result<CropTarget, JsError>> {
        let _ = (feature, element);
        match scope.absent {}
    }
}

/// `BrowserCaptureMediaStreamTrack`: [MDN](https://developer.mozilla.org/docs/Web/API/BrowserCaptureMediaStreamTrack).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BrowserCaptureMediaStreamTrack`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "BrowserCaptureMediaStreamTrack")
)]
pub struct BrowserCaptureMediaStreamTrack {
    pub(in crate::web::sys) parent: MediaStreamTrack,
}

impl std::ops::Deref for BrowserCaptureMediaStreamTrack {
    type Target = MediaStreamTrack;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &MediaStreamTrack {
        &self.parent
    }
}

impl Clone for BrowserCaptureMediaStreamTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BrowserCaptureMediaStreamTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BrowserCaptureMediaStreamTrack {}

impl Handle for BrowserCaptureMediaStreamTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BrowserCaptureMediaStreamTrack {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "BrowserCaptureMediaStreamTrack")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BrowserCaptureMediaStreamTrack {
    /// `BrowserCaptureMediaStreamTrack.cropTo`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BrowserCaptureMediaStreamTrack.cropTo`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cropTo", throws, promise))]
    pub fn crop_to(
        &self,
        feature: crate::web::sys::features::BrowserCaptureMediaStreamTrackCropTo,
        crop_target: Option<&CropTarget>,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, crop_target);
        match self.absent {}
    }

    /// `BrowserCaptureMediaStreamTrack.clone`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BrowserCaptureMediaStreamTrack.clone`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clone"))]
    pub fn clone_browser_capture_media_stream_track(&self) -> BrowserCaptureMediaStreamTrack {
        match self.absent {}
    }
}
