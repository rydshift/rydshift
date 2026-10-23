// What `cssom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgElement {
    /// `SVGElement.style`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "style"))]
    pub fn style(&self) -> CssStyleDeclaration {
        match self.absent {}
    }
}

impl SvgStyleElement {
    /// `SVGStyleElement.sheet`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "sheet"))]
    pub fn sheet(&self) -> Option<CssStyleSheet> {
        match self.absent {}
    }
}

/// `MediaList`: [MDN](https://developer.mozilla.org/docs/Web/API/MediaList).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "MediaList"))]
pub struct MediaList {
    pub(in crate::sys) absent: Absent,
}

impl Clone for MediaList {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for MediaList {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for MediaList {}

impl Handle for MediaList {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for MediaList {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "MediaList"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl MediaList {
    /// `MediaList.mediaText`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "mediaText"))]
    pub fn media_text(&self) -> String {
        match self.absent {}
    }

    /// `MediaList.mediaText`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "mediaText"))]
    pub fn set_media_text(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `MediaList.length`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }

    /// `MediaList.item`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "item"))]
    pub fn item(&self, index: u32) -> Option<String> {
        let _ = index;
        match self.absent {}
    }

    /// `MediaList.appendMedium`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "appendMedium"))]
    pub fn append_medium(&self, medium: &str) {
        let _ = medium;
        match self.absent {}
    }

    /// `MediaList.deleteMedium`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "deleteMedium", throws))]
    pub fn delete_medium(&self, medium: &str) -> Result<(), NotFoundError> {
        let _ = medium;
        match self.absent {}
    }
}

/// `StyleSheet`: [MDN](https://developer.mozilla.org/docs/Web/API/StyleSheet).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "StyleSheet"))]
pub struct StyleSheet {
    pub(in crate::sys) absent: Absent,
}

impl Clone for StyleSheet {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StyleSheet {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StyleSheet {}

impl Handle for StyleSheet {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StyleSheet {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "StyleSheet"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl StyleSheet {
    /// `StyleSheet.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> String {
        match self.absent {}
    }

    /// `StyleSheet.href`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "href", throws))]
    pub fn href(&self) -> Result<Option<String>, JsError> {
        match self.absent {}
    }

    /// `StyleSheet.ownerNode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ownerNode"))]
    pub fn owner_node(&self) -> Option<ElementOrProcessingInstruction> {
        match self.absent {}
    }

    /// `StyleSheet.parentStyleSheet`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "parentStyleSheet"))]
    pub fn parent_style_sheet(&self) -> Option<CssStyleSheet> {
        match self.absent {}
    }

    /// `StyleSheet.title`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `StyleSheet.media`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "media"))]
    pub fn media(&self) -> MediaList {
        match self.absent {}
    }

    /// `StyleSheet.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `StyleSheet.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
