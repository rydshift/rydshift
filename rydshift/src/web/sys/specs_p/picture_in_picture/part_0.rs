// What `picture-in-picture` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.pictureInPictureEnabled`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pictureInPictureEnabled`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pictureInPictureEnabled"))]
    pub fn picture_in_picture_enabled(
        &self,
        feature: crate::web::sys::features::DocumentPictureInPictureEnabled,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.exitPictureInPicture`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.exitPictureInPicture`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "exitPictureInPicture", throws, promise)
    )]
    pub fn exit_picture_in_picture(
        &self,
        feature: crate::web::sys::features::DocumentExitPictureInPicture,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.pictureInPictureElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pictureInPictureElement`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pictureInPictureElement"))]
    pub fn picture_in_picture_element(
        &self,
        feature: crate::web::sys::features::DocumentPictureInPictureElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }
}

impl ShadowRoot {
    /// `ShadowRoot.pictureInPictureElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.pictureInPictureElement`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pictureInPictureElement"))]
    pub fn picture_in_picture_element(
        &self,
        feature: crate::web::sys::features::ShadowRootPictureInPictureElement,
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
        rydshift_tool::web(method = "requestPictureInPicture", throws, promise)
    )]
    pub fn request_picture_in_picture(
        &self,
        feature: crate::web::sys::features::HtmlVideoElementRequestPictureInPicture,
    ) -> Promised<Result<PictureInPictureWindow, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLVideoElement.onenterpictureinpicture`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.enterpictureinpicture_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onenterpictureinpicture"))]
    pub fn onenterpictureinpicture(
        &self,
        feature: crate::web::sys::features::HtmlVideoElementOnenterpictureinpicture,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLVideoElement.onenterpictureinpicture`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.enterpictureinpicture_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onenterpictureinpicture"))]
    pub fn set_onenterpictureinpicture(
        &self,
        feature: crate::web::sys::features::HtmlVideoElementOnenterpictureinpicture,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLVideoElement.onleavepictureinpicture`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.leavepictureinpicture_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onleavepictureinpicture"))]
    pub fn onleavepictureinpicture(
        &self,
        feature: crate::web::sys::features::HtmlVideoElementOnleavepictureinpicture,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLVideoElement.onleavepictureinpicture`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.leavepictureinpicture_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onleavepictureinpicture"))]
    pub fn set_onleavepictureinpicture(
        &self,
        feature: crate::web::sys::features::HtmlVideoElementOnleavepictureinpicture,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLVideoElement.disablePictureInPicture`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.disablePictureInPicture`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "disablePictureInPicture"))]
    pub fn disable_picture_in_picture(
        &self,
        feature: crate::web::sys::features::HtmlVideoElementDisablePictureInPicture,
    ) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLVideoElement.disablePictureInPicture`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.disablePictureInPicture`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "disablePictureInPicture"))]
    pub fn set_disable_picture_in_picture(
        &self,
        feature: crate::web::sys::features::HtmlVideoElementDisablePictureInPicture,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
