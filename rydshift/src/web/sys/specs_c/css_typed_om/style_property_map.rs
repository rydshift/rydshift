// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `StylePropertyMap`: [MDN](https://developer.mozilla.org/docs/Web/API/StylePropertyMap).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMap`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "StylePropertyMap"))]
pub struct StylePropertyMap {
    pub(in crate::web::sys) parent: StylePropertyMapReadOnly,
}

impl std::ops::Deref for StylePropertyMap {
    type Target = StylePropertyMapReadOnly;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &StylePropertyMapReadOnly {
        &self.parent
    }
}

impl Clone for StylePropertyMap {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StylePropertyMap {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StylePropertyMap {}

impl Handle for StylePropertyMap {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StylePropertyMap {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "StylePropertyMap"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl StylePropertyMap {
    /// `StylePropertyMap.set`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMap.set`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "set", throws, variadic))]
    pub fn set(&self, property: &str, values: &[CssStyleValueOrString]) -> Result<(), TypeError> {
        let _ = (property, values);
        match self.absent {}
    }

    /// `StylePropertyMap.append`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMap.append`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "append", throws, variadic))]
    pub fn append(
        &self,
        property: &str,
        values: &[CssStyleValueOrString],
    ) -> Result<(), TypeError> {
        let _ = (property, values);
        match self.absent {}
    }

    /// `StylePropertyMap.delete`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMap.delete`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "delete", throws))]
    pub fn delete(&self, property: &str) -> Result<(), TypeError> {
        let _ = property;
        match self.absent {}
    }

    /// `StylePropertyMap.clear`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.StylePropertyMap.clear`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clear"))]
    pub fn clear(&self) {
        match self.absent {}
    }
}

/// `CSSUnparsedValue`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSUnparsedValue).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSUnparsedValue`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSUnparsedValue"))]
pub struct CssUnparsedValue {
    pub(in crate::web::sys) parent: CssStyleValue,
}

impl std::ops::Deref for CssUnparsedValue {
    type Target = CssStyleValue;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssStyleValue {
        &self.parent
    }
}

impl Clone for CssUnparsedValue {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssUnparsedValue {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssUnparsedValue {}

impl Handle for CssUnparsedValue {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssUnparsedValue {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSUnparsedValue"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssUnparsedValue {
    /// `new CSSUnparsedValue(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSUnparsedValue.CSSUnparsedValue`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CSSUnparsedValue"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::CssUnparsedValue,
        members: &[CssUnparsedSegment],
    ) -> CssUnparsedValue {
        let _ = (feature, members);
        match scope.absent {}
    }

    /// `CSSUnparsedValue.values`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSUnparsedValue.values`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "values"))]
    pub fn values(&self) -> Vec<CssUnparsedSegment> {
        match self.absent {}
    }

    /// `CSSUnparsedValue.length`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSUnparsedValue.length`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "length"))]
    pub fn length(&self) -> u32 {
        match self.absent {}
    }
}
