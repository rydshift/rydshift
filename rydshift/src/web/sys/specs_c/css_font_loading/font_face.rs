// What `css-font-loading` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `FontFace`: [MDN](https://developer.mozilla.org/docs/Web/API/FontFace).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FontFace"))]
pub struct FontFace {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for FontFace {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FontFace {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FontFace {}

impl Handle for FontFace {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FontFace {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FontFace"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FontFace {
    /// `new FontFace(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "FontFace"))]
    pub fn new(scope: &Global, family: &str, source: StringOrBufferSource) -> FontFace {
        let _ = (family, source);
        match scope.absent {}
    }

    /// `new FontFace(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "FontFace"))]
    pub fn new_with_descriptors(
        scope: &Global,
        family: &str,
        source: StringOrBufferSource,
        descriptors: &FontFaceDescriptors,
    ) -> FontFace {
        let _ = (family, source, descriptors);
        match scope.absent {}
    }

    /// `FontFace.family`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "family"))]
    pub fn family(&self) -> String {
        match self.absent {}
    }

    /// `FontFace.family`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "family"))]
    pub fn set_family(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `FontFace.style`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "style"))]
    pub fn style(&self) -> String {
        match self.absent {}
    }

    /// `FontFace.style`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "style"))]
    pub fn set_style(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `FontFace.weight`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "weight"))]
    pub fn weight(&self) -> String {
        match self.absent {}
    }

    /// `FontFace.weight`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "weight"))]
    pub fn set_weight(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `FontFace.stretch`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "stretch"))]
    pub fn stretch(&self) -> String {
        match self.absent {}
    }

    /// `FontFace.stretch`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "stretch"))]
    pub fn set_stretch(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
