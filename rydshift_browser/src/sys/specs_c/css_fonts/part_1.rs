// What `css-fonts` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssFontFeatureValuesMap {
    /// `CSSFontFeatureValuesMap.size`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap.size`).
    #[cfg_attr(rydshift, rydshift::host(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `CSSFontFeatureValuesMap.get`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap.get`).
    #[cfg_attr(rydshift, rydshift::host(method = "get"))]
    pub fn get(&self, key: &str) -> Option<Vec<u32>> {
        let _ = key;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesMap.has`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap.has`).
    #[cfg_attr(rydshift, rydshift::host(method = "has"))]
    pub fn has(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesMap.entries`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap.entries`).
    #[cfg_attr(rydshift, rydshift::host(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, Vec<u32>)> {
        match self.absent {}
    }

    /// `CSSFontFeatureValuesMap.keys`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap.keys`).
    #[cfg_attr(rydshift, rydshift::host(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `CSSFontFeatureValuesMap.values`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap.values`).
    #[cfg_attr(rydshift, rydshift::host(method = "values"))]
    pub fn values(&self) -> Vec<Vec<u32>> {
        match self.absent {}
    }

    /// `CSSFontFeatureValuesMap.set`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap.set`).
    #[cfg_attr(rydshift, rydshift::host(method = "set"))]
    pub fn set(&self, key: &str, value: &[u32]) -> CssFontFeatureValuesMap {
        let _ = (key, value);
        match self.absent {}
    }

    /// `CSSFontFeatureValuesMap.delete`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap.delete`).
    #[cfg_attr(rydshift, rydshift::host(method = "delete"))]
    pub fn delete(&self, key: &str) -> bool {
        let _ = key;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesMap.clear`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap.clear`).
    #[cfg_attr(rydshift, rydshift::host(method = "clear"))]
    pub fn clear(&self) {
        match self.absent {}
    }
}

/// `CSSFontPaletteValuesRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSFontPaletteValuesRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "CSSFontPaletteValuesRule"))]
pub struct CssFontPaletteValuesRule {
    pub(in crate::sys) parent: CssRule,
}

impl std::ops::Deref for CssFontPaletteValuesRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssFontPaletteValuesRule {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssFontPaletteValuesRule {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssFontPaletteValuesRule {}

impl Handle for CssFontPaletteValuesRule {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssFontPaletteValuesRule {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSFontPaletteValuesRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssFontPaletteValuesRule {
    /// `CSSFontPaletteValuesRule.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontPaletteValuesRule.fontFamily`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "fontFamily"))]
    pub fn font_family(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontPaletteValuesRule.basePalette`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "basePalette"))]
    pub fn base_palette(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontPaletteValuesRule.overrideColors`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "overrideColors"))]
    pub fn override_colors(&self) -> String {
        match self.absent {}
    }
}

impl CssRule {
    /// `CSSRule.FONT_FEATURE_VALUES_RULE`.
    pub const FONT_FEATURE_VALUES_RULE: u16 = 14;
}
