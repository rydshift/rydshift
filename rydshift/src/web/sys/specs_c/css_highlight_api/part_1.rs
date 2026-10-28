// What `css-highlight-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HighlightRegistry {
    /// `HighlightRegistry.size`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HighlightRegistry.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `HighlightRegistry.get`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HighlightRegistry.get`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get"))]
    pub fn get(&self, key: &str) -> Option<Highlight> {
        let _ = key;
        match self.absent {}
    }

    /// `HighlightRegistry.has`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HighlightRegistry.has`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has"))]
    pub fn has(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `HighlightRegistry.entries`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HighlightRegistry.entries`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, Highlight)> {
        match self.absent {}
    }

    /// `HighlightRegistry.keys`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HighlightRegistry.keys`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `HighlightRegistry.values`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HighlightRegistry.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<Highlight> {
        match self.absent {}
    }

    /// `HighlightRegistry.set`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HighlightRegistry.set`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "set"))]
    pub fn set(&self, key: &str, value: &Highlight) -> HighlightRegistry {
        let _ = (key, value);
        match self.absent {}
    }

    /// `HighlightRegistry.delete`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HighlightRegistry.delete`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete"))]
    pub fn delete(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `HighlightRegistry.clear`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HighlightRegistry.clear`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear"))]
    pub fn clear(&self) {
        match self.absent {}
    }

    /// `HighlightRegistry.highlightsFromPoint`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.HighlightRegistry.highlightsFromPoint`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "highlightsFromPoint"))]
    pub fn highlights_from_point(
        &self,
        feature: crate::web::sys::features::HighlightRegistryHighlightsFromPoint,
        x: f32,
        y: f32,
    ) -> Vec<HighlightHitResult> {
        let _ = (feature, x, y);
        match self.absent {}
    }
}

impl HighlightRegistry {
    /// `HighlightRegistry.highlightsFromPoint`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.HighlightRegistry.highlightsFromPoint`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "highlightsFromPoint"))]
    pub fn highlights_from_point_with_options(
        &self,
        feature: crate::web::sys::features::HighlightRegistryHighlightsFromPoint,
        x: f32,
        y: f32,
        options: &HighlightsFromPointOptions,
    ) -> Vec<HighlightHitResult> {
        let _ = (feature, x, y, options);
        match self.absent {}
    }
}

/// The enumeration `HighlightType`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum HighlightType {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "highlight"))]
    Highlight,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "spelling-error"))]
    SpellingError,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "grammar-error"))]
    GrammarError,
}

/// The dictionary `HighlightHitResult`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct HighlightHitResult {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "highlight"))]
    pub highlight: Option<Highlight>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "ranges"))]
    pub ranges: Option<Vec<AbstractRange>>,
}

/// The dictionary `HighlightsFromPointOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct HighlightsFromPointOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "shadowRoots"))]
    pub shadow_roots: Option<Vec<ShadowRoot>>,
}
