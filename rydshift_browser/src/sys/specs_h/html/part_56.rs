// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlMediaElement {
    /// `HTMLMediaElement.error`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "error"))]
    pub fn error(&self) -> Option<MediaError> {
        match self.absent {}
    }

    /// `HTMLMediaElement.src`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "src"))]
    pub fn src(&self) -> String {
        match self.absent {}
    }

    /// `HTMLMediaElement.src`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "src"))]
    pub fn set_src(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.srcObject`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.srcObject`).
    #[cfg_attr(rydshift, rydshift::host(getter = "srcObject"))]
    pub fn src_object(
        &self,
        feature: crate::features::HtmlMediaElementSrcObject,
    ) -> Option<MediaProvider> {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMediaElement.srcObject`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.srcObject`).
    #[cfg_attr(rydshift, rydshift::host(setter = "srcObject", throws))]
    pub fn set_src_object(
        &self,
        feature: crate::features::HtmlMediaElementSrcObject,
        value: Option<MediaProvider>,
    ) -> Result<(), JsError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMediaElement.currentSrc`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "currentSrc"))]
    pub fn current_src(&self) -> String {
        match self.absent {}
    }

    /// `HTMLMediaElement.crossOrigin`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "crossOrigin"))]
    pub fn cross_origin(&self) -> Option<String> {
        match self.absent {}
    }

    /// `HTMLMediaElement.crossOrigin`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "crossOrigin"))]
    pub fn set_cross_origin(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.networkState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "networkState"))]
    pub fn network_state(&self) -> u16 {
        match self.absent {}
    }

    /// `HTMLMediaElement.preload`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "preload"))]
    pub fn preload(&self) -> String {
        match self.absent {}
    }
}

impl HtmlMediaElement {
    /// `HTMLMediaElement.preload`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "preload"))]
    pub fn set_preload(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.buffered`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "buffered"))]
    pub fn buffered(&self) -> TimeRanges {
        match self.absent {}
    }

    /// `HTMLMediaElement.load`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "load", throws))]
    pub fn load(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `HTMLMediaElement.canPlayType`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "canPlayType"))]
    pub fn can_play_type(&self, type_: &str) -> CanPlayTypeResult {
        let _ = type_;
        match self.absent {}
    }

    /// `HTMLMediaElement.readyState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "readyState"))]
    pub fn ready_state(&self) -> u16 {
        match self.absent {}
    }

    /// `HTMLMediaElement.seeking`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "seeking"))]
    pub fn seeking(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLMediaElement.currentTime`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "currentTime"))]
    pub fn current_time(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMediaElement.currentTime`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "currentTime"))]
    pub fn set_current_time(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.fastSeek`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.fastSeek`).
    #[cfg_attr(rydshift, rydshift::host(method = "fastSeek", throws))]
    pub fn fast_seek(
        &self,
        feature: crate::features::HtmlMediaElementFastSeek,
        time: f64,
    ) -> Result<(), JsError> {
        let _ = (feature, time);
        match self.absent {}
    }

    /// `HTMLMediaElement.duration`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }
}
