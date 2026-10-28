// What `css-fonts` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSFontFeatureValuesRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSFontFeatureValuesRule).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSFontFeatureValuesRule"))]
pub struct CssFontFeatureValuesRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssFontFeatureValuesRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssFontFeatureValuesRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssFontFeatureValuesRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssFontFeatureValuesRule {}

impl Handle for CssFontFeatureValuesRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssFontFeatureValuesRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSFontFeatureValuesRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssFontFeatureValuesRule {
    /// `CSSFontFeatureValuesRule.fontFamily`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.fontFamily`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fontFamily"))]
    pub fn font_family(&self) -> String {
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.fontFamily`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.fontFamily`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fontFamily"))]
    pub fn set_font_family(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.annotation`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.annotation`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "annotation"))]
    pub fn annotation(
        &self,
        feature: crate::web::sys::features::CssFontFeatureValuesRuleAnnotation,
    ) -> CssFontFeatureValuesMap {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.ornaments`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.ornaments`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ornaments"))]
    pub fn ornaments(
        &self,
        feature: crate::web::sys::features::CssFontFeatureValuesRuleOrnaments,
    ) -> CssFontFeatureValuesMap {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.stylistic`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.stylistic`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "stylistic"))]
    pub fn stylistic(
        &self,
        feature: crate::web::sys::features::CssFontFeatureValuesRuleStylistic,
    ) -> CssFontFeatureValuesMap {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.swash`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.swash`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "swash"))]
    pub fn swash(
        &self,
        feature: crate::web::sys::features::CssFontFeatureValuesRuleSwash,
    ) -> CssFontFeatureValuesMap {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.characterVariant`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.characterVariant`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "characterVariant"))]
    pub fn character_variant(
        &self,
        feature: crate::web::sys::features::CssFontFeatureValuesRuleCharacterVariant,
    ) -> CssFontFeatureValuesMap {
        let _ = feature;
        match self.absent {}
    }

    /// `CSSFontFeatureValuesRule.styleset`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesRule.styleset`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "styleset"))]
    pub fn styleset(
        &self,
        feature: crate::web::sys::features::CssFontFeatureValuesRuleStyleset,
    ) -> CssFontFeatureValuesMap {
        let _ = feature;
        match self.absent {}
    }
}

/// `CSSFontFeatureValuesMap`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSFontFeatureValuesMap).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSSFontFeatureValuesMap`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSFontFeatureValuesMap"))]
pub struct CssFontFeatureValuesMap {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CssFontFeatureValuesMap {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssFontFeatureValuesMap {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssFontFeatureValuesMap {}

impl Handle for CssFontFeatureValuesMap {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssFontFeatureValuesMap {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSFontFeatureValuesMap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
