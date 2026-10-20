// What `css-fonts` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssRule {
    /// `CSSRule.FONT_FEATURE_VALUES_RULE`.
    pub const FONT_FEATURE_VALUES_RULE: u16 = 14;
}

/// `CSSFontFeatureValuesRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSFontFeatureValuesRule).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule`).
#[cfg_attr(rydshift, rydshift::host(interface = "CSSFontFeatureValuesRule"))]
pub struct CssFontFeatureValuesRule {
    pub(in crate::sys) parent: CssRule,
}

impl std::ops::Deref for CssFontFeatureValuesRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssFontFeatureValuesRule {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssFontFeatureValuesRule {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssFontFeatureValuesRule {}

impl Handle for CssFontFeatureValuesRule {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssFontFeatureValuesRule {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSFontFeatureValuesRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssFontFeatureValuesRule {
    /// `CSSFontFeatureValuesRule.fontFamily`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.fontFamily`).
    #[cfg_attr(rydshift, rydshift::host(getter = "fontFamily"))]
    pub fn font_family(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.fontFamily`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.fontFamily`).
    #[cfg_attr(rydshift, rydshift::host(setter = "fontFamily"))]
    pub fn set_font_family(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.annotation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.annotation`).
    #[cfg_attr(rydshift, rydshift::host(getter = "annotation"))]
    pub fn annotation(
        &self,
        feature: crate::features::CssFontFeatureValuesRuleAnnotation,
    ) -> CssFontFeatureValuesMap {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.ornaments`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.ornaments`).
    #[cfg_attr(rydshift, rydshift::host(getter = "ornaments"))]
    pub fn ornaments(
        &self,
        feature: crate::features::CssFontFeatureValuesRuleOrnaments,
    ) -> CssFontFeatureValuesMap {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.stylistic`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.stylistic`).
    #[cfg_attr(rydshift, rydshift::host(getter = "stylistic"))]
    pub fn stylistic(
        &self,
        feature: crate::features::CssFontFeatureValuesRuleStylistic,
    ) -> CssFontFeatureValuesMap {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.swash`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.swash`).
    #[cfg_attr(rydshift, rydshift::host(getter = "swash"))]
    pub fn swash(
        &self,
        feature: crate::features::CssFontFeatureValuesRuleSwash,
    ) -> CssFontFeatureValuesMap {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.characterVariant`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.characterVariant`).
    #[cfg_attr(rydshift, rydshift::host(getter = "characterVariant"))]
    pub fn character_variant(
        &self,
        feature: crate::features::CssFontFeatureValuesRuleCharacterVariant,
    ) -> CssFontFeatureValuesMap {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.styleset`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.styleset`).
    #[cfg_attr(rydshift, rydshift::host(getter = "styleset"))]
    pub fn styleset(
        &self,
        feature: crate::features::CssFontFeatureValuesRuleStyleset,
    ) -> CssFontFeatureValuesMap {
        let _ = feature;
        match self.absent {}
    }
}

/// `CSSFontFeatureValuesMap`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSFontFeatureValuesMap).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap`).
#[cfg_attr(rydshift, rydshift::host(interface = "CSSFontFeatureValuesMap"))]
pub struct CssFontFeatureValuesMap {
    pub(in crate::sys) absent: Absent,
}

impl Clone for CssFontFeatureValuesMap {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssFontFeatureValuesMap {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssFontFeatureValuesMap {}

impl Handle for CssFontFeatureValuesMap {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssFontFeatureValuesMap {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSFontFeatureValuesMap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
