// What `webcodecs` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl VideoFrame {
    /// `new VideoFrame(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.VideoFrame`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "VideoFrame", throws))]
    pub fn new_with_canvas_image_source(
        scope: &Global,
        feature: crate::web::sys::features::VideoFrame,
        image: CanvasImageSource,
    ) -> Result<VideoFrame, VideoFrameConstructorError> {
        let _ = (feature, image);
        match scope.absent {}
    }

    /// `new VideoFrame(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.VideoFrame`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "VideoFrame", throws))]
    pub fn new_with_canvas_image_source_and_video_frame_init(
        scope: &Global,
        feature: crate::web::sys::features::VideoFrame,
        image: CanvasImageSource,
        init: &VideoFrameInit,
    ) -> Result<VideoFrame, VideoFrameConstructorError> {
        let _ = (feature, image, init);
        match scope.absent {}
    }

    /// `new VideoFrame(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.VideoFrame`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "VideoFrame", throws))]
    pub fn new_with_allow_shared_buffer_source_and_video_frame_buffer_init(
        scope: &Global,
        feature: crate::web::sys::features::VideoFrame,
        data: &[u8],
        init: &VideoFrameBufferInit,
    ) -> Result<VideoFrame, VideoFrameConstructorError> {
        let _ = (feature, data, init);
        match scope.absent {}
    }

    /// `VideoFrame.format`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.format`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "format"))]
    pub fn format(&self) -> Option<VideoPixelFormat> {
        match self.absent {}
    }

    /// `VideoFrame.codedWidth`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.codedWidth`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "codedWidth"))]
    pub fn coded_width(&self) -> u32 {
        match self.absent {}
    }

    /// `VideoFrame.codedHeight`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.codedHeight`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "codedHeight"))]
    pub fn coded_height(&self) -> u32 {
        match self.absent {}
    }

    /// `VideoFrame.codedRect`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.codedRect`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "codedRect"))]
    pub fn coded_rect(&self) -> Option<DomRectReadOnly> {
        match self.absent {}
    }

    /// `VideoFrame.visibleRect`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.VideoFrame.visibleRect`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "visibleRect"))]
    pub fn visible_rect(&self) -> Option<DomRectReadOnly> {
        match self.absent {}
    }

    /// `VideoFrame.rotation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VideoFrame.rotation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "rotation"))]
    pub fn rotation(&self, feature: crate::web::sys::features::VideoFrameRotation) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `VideoFrame.flip`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.VideoFrame.flip`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "flip"))]
    pub fn flip(&self, feature: crate::web::sys::features::VideoFrameFlip) -> bool {
        let _ = feature;
        match self.absent {}
    }
}
