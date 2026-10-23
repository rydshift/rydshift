// What `picture-in-picture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.pictureInPictureEnabled`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pictureInPictureEnabled`).
    #[cfg_attr(rydshift, rydshift::host(getter = "pictureInPictureEnabled"))]
    pub fn picture_in_picture_enabled(
        &self,
        feature: crate::features::DocumentPictureInPictureEnabled,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.exitPictureInPicture`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.exitPictureInPicture`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "exitPictureInPicture", throws, promise)
    )]
    pub fn exit_picture_in_picture(
        &self,
        feature: crate::features::DocumentExitPictureInPicture,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.pictureInPictureElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pictureInPictureElement`).
    #[cfg_attr(rydshift, rydshift::host(getter = "pictureInPictureElement"))]
    pub fn picture_in_picture_element(
        &self,
        feature: crate::features::DocumentPictureInPictureElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }
}

impl ShadowRoot {
    /// `ShadowRoot.pictureInPictureElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.pictureInPictureElement`).
    #[cfg_attr(rydshift, rydshift::host(getter = "pictureInPictureElement"))]
    pub fn picture_in_picture_element(
        &self,
        feature: crate::features::ShadowRootPictureInPictureElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }
}

impl HtmlVideoElement {
    /// `HTMLVideoElement.requestPictureInPicture`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.requestPictureInPicture`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "requestPictureInPicture", throws, promise)
    )]
    pub fn request_picture_in_picture(
        &self,
        feature: crate::features::HtmlVideoElementRequestPictureInPicture,
    ) -> Promised<Result<PictureInPictureWindow, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLVideoElement.onenterpictureinpicture`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.enterpictureinpicture_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onenterpictureinpicture"))]
    pub fn onenterpictureinpicture(
        &self,
        feature: crate::features::HtmlVideoElementOnenterpictureinpicture,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLVideoElement.onenterpictureinpicture`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.enterpictureinpicture_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onenterpictureinpicture"))]
    pub fn set_onenterpictureinpicture(
        &self,
        feature: crate::features::HtmlVideoElementOnenterpictureinpicture,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLVideoElement.onleavepictureinpicture`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.leavepictureinpicture_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onleavepictureinpicture"))]
    pub fn onleavepictureinpicture(
        &self,
        feature: crate::features::HtmlVideoElementOnleavepictureinpicture,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLVideoElement.onleavepictureinpicture`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.leavepictureinpicture_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onleavepictureinpicture"))]
    pub fn set_onleavepictureinpicture(
        &self,
        feature: crate::features::HtmlVideoElementOnleavepictureinpicture,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLVideoElement.disablePictureInPicture`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.disablePictureInPicture`).
    #[cfg_attr(rydshift, rydshift::host(getter = "disablePictureInPicture"))]
    pub fn disable_picture_in_picture(
        &self,
        feature: crate::features::HtmlVideoElementDisablePictureInPicture,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLVideoElement.disablePictureInPicture`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.disablePictureInPicture`).
    #[cfg_attr(rydshift, rydshift::host(setter = "disablePictureInPicture"))]
    pub fn set_disable_picture_in_picture(
        &self,
        feature: crate::features::HtmlVideoElementDisablePictureInPicture,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `PictureInPictureWindow`: [MDN](https://developer.mozilla.org/docs/Web/API/PictureInPictureWindow).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureWindow`).
#[cfg_attr(rydshift, rydshift::host(interface = "PictureInPictureWindow"))]
pub struct PictureInPictureWindow {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for PictureInPictureWindow {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for PictureInPictureWindow {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PictureInPictureWindow {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PictureInPictureWindow {}

impl Handle for PictureInPictureWindow {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PictureInPictureWindow {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PictureInPictureWindow"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
