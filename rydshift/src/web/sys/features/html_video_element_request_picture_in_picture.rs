// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `HTMLVideoElement.requestPictureInPicture`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.requestPictureInPicture`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlVideoElementRequestPictureInPicture {
    _detected: (),
}

impl HtmlVideoElementRequestPictureInPicture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLVideoElement.requestPictureInPicture")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLVideoElement.onenterpictureinpicture`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.enterpictureinpicture_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlVideoElementOnenterpictureinpicture {
    _detected: (),
}

impl HtmlVideoElementOnenterpictureinpicture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLVideoElement.onenterpictureinpicture")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLVideoElement.onleavepictureinpicture`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.leavepictureinpicture_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlVideoElementOnleavepictureinpicture {
    _detected: (),
}

impl HtmlVideoElementOnleavepictureinpicture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLVideoElement.onleavepictureinpicture")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLVideoElement.disablePictureInPicture`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.disablePictureInPicture`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlVideoElementDisablePictureInPicture {
    _detected: (),
}

impl HtmlVideoElementDisablePictureInPicture {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLVideoElement.disablePictureInPicture")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLVideoElement.requestVideoFrameCallback`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.requestVideoFrameCallback`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlVideoElementRequestVideoFrameCallback {
    _detected: (),
}

impl HtmlVideoElementRequestVideoFrameCallback {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLVideoElement.requestVideoFrameCallback")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLVideoElement.cancelVideoFrameCallback`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.cancelVideoFrameCallback`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlVideoElementCancelVideoFrameCallback {
    _detected: (),
}

impl HtmlVideoElementCancelVideoFrameCallback {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLVideoElement.cancelVideoFrameCallback")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMediaElement.srcObject`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.srcObject`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementSrcObject {
    _detected: (),
}

impl HtmlMediaElementSrcObject {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.srcObject")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMediaElement.fastSeek`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.fastSeek`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementFastSeek {
    _detected: (),
}

impl HtmlMediaElementFastSeek {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.fastSeek")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMediaElement.getStartDate`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.getStartDate`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementGetStartDate {
    _detected: (),
}

impl HtmlMediaElementGetStartDate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.getStartDate")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLMediaElement.volume`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.volume`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlMediaElementVolume {
    _detected: (),
}

impl HtmlMediaElementVolume {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "HTMLMediaElement.volume")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
