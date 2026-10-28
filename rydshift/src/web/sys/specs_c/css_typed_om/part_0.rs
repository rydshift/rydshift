// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgElement {
    /// `SVGElement.attributeStyleMap`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.SVGElement.attributeStyleMap`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "attributeStyleMap"))]
    pub fn attribute_style_map(
        &self,
        feature: crate::web::sys::features::SvgElementAttributeStyleMap,
    ) -> StylePropertyMap {
        let _ = feature;
        match self.absent {}
    }
}

/// `CSSStyleValue`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSStyleValue).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSStyleValue`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSStyleValue"))]
pub struct CssStyleValue {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for CssStyleValue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssStyleValue {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssStyleValue {}

impl Handle for CssStyleValue {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssStyleValue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSStyleValue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssStyleValue {
    /// `CSSStyleValue.parse`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSStyleValue.parse_static`).
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "CSSStyleValue.parse"))]
    pub fn parse(
        scope: &Global,
        feature: crate::web::sys::features::CssStyleValue,
        property: &str,
        css_text: &str,
    ) -> CssStyleValue {
        let _ = (feature, property, css_text);
        match scope.absent {}
    }

    /// `CSSStyleValue.parseAll`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSStyleValue.parseAll_static`).
    #[cfg_attr(rydshift, rydshift_tool::web(static_method = "CSSStyleValue.parseAll"))]
    pub fn parse_all(
        scope: &Global,
        feature: crate::web::sys::features::CssStyleValue,
        property: &str,
        css_text: &str,
    ) -> Vec<CssStyleValue> {
        let _ = (feature, property, css_text);
        match scope.absent {}
    }
}

/// `StylePropertyMapReadOnly`: [MDN](https://developer.mozilla.org/docs/Web/API/StylePropertyMapReadOnly).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMapReadOnly`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "StylePropertyMapReadOnly"))]
pub struct StylePropertyMapReadOnly {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for StylePropertyMapReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StylePropertyMapReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StylePropertyMapReadOnly {}

impl Handle for StylePropertyMapReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StylePropertyMapReadOnly {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "StylePropertyMapReadOnly"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl StylePropertyMapReadOnly {
    /// `StylePropertyMapReadOnly.entries`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMapReadOnly.entries`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "entries"))]
    pub fn entries(&self) -> Vec<(String, Vec<CssStyleValue>)> {
        match self.absent {}
    }

    /// `StylePropertyMapReadOnly.keys`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMapReadOnly.keys`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "keys"))]
    pub fn keys(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `StylePropertyMapReadOnly.values`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMapReadOnly.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<Vec<CssStyleValue>> {
        match self.absent {}
    }

    /// `StylePropertyMapReadOnly.get`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMapReadOnly.get`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "get", throws))]
    pub fn get(&self, property: &str) -> Result<Option<CssStyleValue>, TypeError> {
        let _ = property;
        match self.absent {}
    }

    /// `StylePropertyMapReadOnly.getAll`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMapReadOnly.getAll`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getAll", throws))]
    pub fn get_all(&self, property: &str) -> Result<Vec<CssStyleValue>, TypeError> {
        let _ = property;
        match self.absent {}
    }

    /// `StylePropertyMapReadOnly.has`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMapReadOnly.has`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "has", throws))]
    pub fn has(&self, property: &str) -> Result<bool, TypeError> {
        let _ = property;
        match self.absent {}
    }

    /// `StylePropertyMapReadOnly.size`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMapReadOnly.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }
}
