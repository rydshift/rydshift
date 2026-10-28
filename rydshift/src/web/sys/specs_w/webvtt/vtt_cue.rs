// What `webvtt` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `VTTCue`: [MDN](https://developer.mozilla.org/docs/Web/API/VTTCue).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "VTTCue"))]
pub struct VttCue {
    pub(in crate::web::sys) parent: TextTrackCue,
}

impl std::ops::Deref for VttCue {
    type Target = TextTrackCue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &TextTrackCue {
        &self.parent
    }
}

impl Clone for VttCue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VttCue {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VttCue {}

impl Handle for VttCue {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VttCue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VTTCue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl VttCue {
    /// `new VTTCue(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "VTTCue", throws))]
    pub fn new(
        scope: &Window,
        start_time: f64,
        end_time: f64,
        text: &str,
    ) -> Result<VttCue, JsError> {
        let _ = (start_time, end_time, text);
        match scope.absent {}
    }

    /// `VTTCue.region`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.region`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "region"))]
    pub fn region(&self, feature: crate::web::sys::features::VttCueRegion) -> Option<VttRegion> {
        let _ = feature;
        match self.absent {}
    }

    /// `VTTCue.region`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.region`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "region"))]
    pub fn set_region(
        &self,
        feature: crate::web::sys::features::VttCueRegion,
        value: Option<&VttRegion>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `VTTCue.vertical`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vertical"))]
    pub fn vertical(&self) -> DirectionSetting {
        match self.absent {}
    }

    /// `VTTCue.vertical`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "vertical"))]
    pub fn set_vertical(&self, value: DirectionSetting) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTCue.snapToLines`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "snapToLines"))]
    pub fn snap_to_lines(&self) -> bool {
        match self.absent {}
    }

    /// `VTTCue.snapToLines`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "snapToLines"))]
    pub fn set_snap_to_lines(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTCue.line`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "line"))]
    pub fn line(&self) -> JsValue {
        match self.absent {}
    }

    /// `VTTCue.line`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "line"))]
    pub fn set_line(&self, value: LineAndPositionSetting) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTCue.lineAlign`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.lineAlign`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lineAlign"))]
    pub fn line_align(
        &self,
        feature: crate::web::sys::features::VttCueLineAlign,
    ) -> LineAlignSetting {
        let _ = feature;
        match self.absent {}
    }
}
