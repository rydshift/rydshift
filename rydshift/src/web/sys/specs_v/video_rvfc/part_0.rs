// What `video-rvfc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlVideoElement {
    /// `HTMLVideoElement.requestVideoFrameCallback`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.requestVideoFrameCallback`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "requestVideoFrameCallback"))]
    pub fn request_video_frame_callback(
        &self,
        feature: crate::web::sys::features::HtmlVideoElementRequestVideoFrameCallback,
        callback: &JsFunction,
    ) -> u32 {
        let _ = (feature, callback);
        match self.absent {}
    }

    /// `HTMLVideoElement.cancelVideoFrameCallback`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLVideoElement.cancelVideoFrameCallback`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "cancelVideoFrameCallback"))]
    pub fn cancel_video_frame_callback(
        &self,
        feature: crate::web::sys::features::HtmlVideoElementCancelVideoFrameCallback,
        handle: u32,
    ) {
        let _ = (feature, handle);
        match self.absent {}
    }
}
