// What `webvtt` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl VttCue {
    /// `VTTCue.lineAlign`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.lineAlign`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lineAlign"))]
    pub fn set_line_align(
        &self,
        feature: crate::web::sys::features::VttCueLineAlign,
        value: LineAlignSetting,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `VTTCue.position`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "position"))]
    pub fn position(&self) -> JsValue {
        match self.absent {}
    }

    /// `VTTCue.position`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "position"))]
    pub fn set_position(&self, value: LineAndPositionSetting) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTCue.positionAlign`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.positionAlign`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "positionAlign"))]
    pub fn position_align(
        &self,
        feature: crate::web::sys::features::VttCuePositionAlign,
    ) -> PositionAlignSetting {
        let _ = feature;
        match self.absent {}
    }

    /// `VTTCue.positionAlign`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTCue.positionAlign`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "positionAlign"))]
    pub fn set_position_align(
        &self,
        feature: crate::web::sys::features::VttCuePositionAlign,
        value: PositionAlignSetting,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `VTTCue.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> f64 {
        match self.absent {}
    }

    /// `VTTCue.size`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "size"))]
    pub fn set_size(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTCue.align`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "align"))]
    pub fn align(&self) -> AlignSetting {
        match self.absent {}
    }

    /// `VTTCue.align`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(&self, value: AlignSetting) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTCue.text`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "text"))]
    pub fn text(&self) -> String {
        match self.absent {}
    }
}

impl VttCue {
    /// `VTTCue.text`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "text"))]
    pub fn set_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `VTTCue.getCueAsHTML`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getCueAsHTML"))]
    pub fn get_cue_as_html(&self) -> DocumentFragment {
        match self.absent {}
    }
}

/// `VTTRegion`: [MDN](https://developer.mozilla.org/docs/Web/API/VTTRegion).
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.VTTRegion`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "VTTRegion"))]
pub struct VttRegion {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for VttRegion {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for VttRegion {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for VttRegion {}

impl Handle for VttRegion {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for VttRegion {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "VTTRegion"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
