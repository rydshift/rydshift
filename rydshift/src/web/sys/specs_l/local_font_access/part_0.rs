// What `local-font-access` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.queryLocalFonts`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.queryLocalFonts`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "queryLocalFonts", throws, promise)
    )]
    pub fn query_local_fonts(
        &self,
        feature: crate::web::sys::features::WindowQueryLocalFonts,
    ) -> Promised<Result<Vec<FontData>, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.queryLocalFonts`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Window.queryLocalFonts`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "queryLocalFonts", throws, promise)
    )]
    pub fn query_local_fonts_with_options(
        &self,
        feature: crate::web::sys::features::WindowQueryLocalFonts,
        options: &QueryOptions,
    ) -> Promised<Result<Vec<FontData>, JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }
}

/// `FontData`: [MDN](https://developer.mozilla.org/docs/Web/API/FontData).
/// Shipped by Blink, not by every engine (browser-compat-data `api.FontData`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "FontData"))]
pub struct FontData {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for FontData {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FontData {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FontData {}

impl Handle for FontData {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FontData {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "FontData"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl FontData {
    /// `FontData.blob`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FontData.blob`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "blob", promise))]
    pub fn blob(&self) -> Promised<Blob> {
        match self.absent {}
    }

    /// `FontData.postscriptName`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FontData.postscriptName`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "postscriptName"))]
    pub fn postscript_name(&self) -> String {
        match self.absent {}
    }

    /// `FontData.fullName`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FontData.fullName`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fullName"))]
    pub fn full_name(&self) -> String {
        match self.absent {}
    }

    /// `FontData.family`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FontData.family`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "family"))]
    pub fn family(&self) -> String {
        match self.absent {}
    }

    /// `FontData.style`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.FontData.style`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "style"))]
    pub fn style(&self) -> String {
        match self.absent {}
    }
}

/// The dictionary `QueryOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct QueryOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "postscriptNames"))]
    pub postscript_names: Option<Vec<String>>,
}
