// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlMediaElement {
    /// `HTMLMediaElement.getStartDate`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.getStartDate`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getStartDate"))]
    pub fn get_start_date(
        &self,
        feature: crate::web::sys::features::HtmlMediaElementGetStartDate,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMediaElement.paused`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "paused"))]
    pub fn paused(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLMediaElement.defaultPlaybackRate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "defaultPlaybackRate"))]
    pub fn default_playback_rate(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMediaElement.defaultPlaybackRate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "defaultPlaybackRate"))]
    pub fn set_default_playback_rate(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.playbackRate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "playbackRate"))]
    pub fn playback_rate(&self) -> f64 {
        match self.absent {}
    }

    /// `HTMLMediaElement.playbackRate`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "playbackRate", throws))]
    pub fn set_playback_rate(&self, value: f64) -> Result<(), NotSupportedError> {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.preservesPitch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "preservesPitch"))]
    pub fn preserves_pitch(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLMediaElement.preservesPitch`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "preservesPitch"))]
    pub fn set_preserves_pitch(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.played`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "played"))]
    pub fn played(&self) -> TimeRanges {
        match self.absent {}
    }

    /// `HTMLMediaElement.seekable`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "seekable"))]
    pub fn seekable(&self) -> TimeRanges {
        match self.absent {}
    }
}

impl HtmlMediaElement {
    /// `HTMLMediaElement.ended`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ended"))]
    pub fn ended(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLMediaElement.autoplay`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "autoplay"))]
    pub fn autoplay(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLMediaElement.autoplay`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "autoplay"))]
    pub fn set_autoplay(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.loop`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "loop"))]
    pub fn loop_(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLMediaElement.loop`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "loop"))]
    pub fn set_loop_(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.play`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "play", throws, promise))]
    pub fn play(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `HTMLMediaElement.pause`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "pause", throws))]
    pub fn pause(&self) -> Result<(), JsError> {
        match self.absent {}
    }

    /// `HTMLMediaElement.controls`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "controls"))]
    pub fn controls(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLMediaElement.controls`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "controls"))]
    pub fn set_controls(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLMediaElement.volume`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMediaElement.volume`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "volume"))]
    pub fn volume(&self, feature: crate::web::sys::features::HtmlMediaElementVolume) -> f64 {
        let _ = feature;
        match self.absent {}
    }
}
