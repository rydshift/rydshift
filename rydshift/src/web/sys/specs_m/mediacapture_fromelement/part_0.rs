// What `mediacapture-fromelement` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlMediaElement {
    /// `HTMLMediaElement.captureStream`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.HTMLMediaElement.captureStream`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "captureStream"))]
    pub fn capture_stream(
        &self,
        feature: crate::web::sys::features::HtmlMediaElementCaptureStream,
    ) -> MediaStream {
        let _ = feature;
        match self.absent {}
    }
}

impl HtmlCanvasElement {
    /// `HTMLCanvasElement.captureStream`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "captureStream", throws))]
    pub fn capture_stream(&self) -> Result<MediaStream, JsError> {
        match self.absent {}
    }

    /// `HTMLCanvasElement.captureStream`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "captureStream", throws))]
    pub fn capture_stream_with_frame_request_rate(
        &self,
        frame_request_rate: f64,
    ) -> Result<MediaStream, JsError> {
        let _ = frame_request_rate;
        match self.absent {}
    }
}

/// `CanvasCaptureMediaStreamTrack`: [MDN](https://developer.mozilla.org/docs/Web/API/CanvasCaptureMediaStreamTrack).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CanvasCaptureMediaStreamTrack`).
#[cfg_attr(
    rydshift,
    rydshift_tool::web(interface = "CanvasCaptureMediaStreamTrack")
)]
pub struct CanvasCaptureMediaStreamTrack {
    pub(in crate::web::sys) parent: MediaStreamTrack,
}

impl std::ops::Deref for CanvasCaptureMediaStreamTrack {
    type Target = MediaStreamTrack;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &MediaStreamTrack {
        &self.parent
    }
}

impl Clone for CanvasCaptureMediaStreamTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CanvasCaptureMediaStreamTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CanvasCaptureMediaStreamTrack {}

impl Handle for CanvasCaptureMediaStreamTrack {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CanvasCaptureMediaStreamTrack {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "CanvasCaptureMediaStreamTrack")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CanvasCaptureMediaStreamTrack {
    /// `CanvasCaptureMediaStreamTrack.canvas`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CanvasCaptureMediaStreamTrack.canvas`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "canvas"))]
    pub fn canvas(&self) -> HtmlCanvasElement {
        match self.absent {}
    }

    /// `CanvasCaptureMediaStreamTrack.requestFrame`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CanvasCaptureMediaStreamTrack.requestFrame`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "requestFrame"))]
    pub fn request_frame(&self) {
        match self.absent {}
    }
}
