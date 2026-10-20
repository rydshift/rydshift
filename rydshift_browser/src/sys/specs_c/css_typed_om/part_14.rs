// What `css-typed-om` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.computedStyleMap`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Element.computedStyleMap`).
    #[cfg_attr(rydshift, rydshift::host(method = "computedStyleMap"))]
    pub fn computed_style_map(
        &self,
        feature: crate::features::ElementComputedStyleMap,
    ) -> StylePropertyMapReadOnly {
        let _ = feature;
        match self.absent {}
    }
}

impl MathMlElement {
    /// `MathMLElement.attributeStyleMap`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.MathMLElement.attributeStyleMap`).
    #[cfg_attr(rydshift, rydshift::host(getter = "attributeStyleMap"))]
    pub fn attribute_style_map(
        &self,
        feature: crate::features::MathMlElementAttributeStyleMap,
    ) -> StylePropertyMap {
        let _ = feature;
        match self.absent {}
    }
}

impl HtmlElement {
    /// `HTMLElement.attributeStyleMap`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.HTMLElement.attributeStyleMap`).
    #[cfg_attr(rydshift, rydshift::host(getter = "attributeStyleMap"))]
    pub fn attribute_style_map(
        &self,
        feature: crate::features::HtmlElementAttributeStyleMap,
    ) -> StylePropertyMap {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `CSSNumericType`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CssNumericType {
    #[cfg_attr(rydshift, rydshift::host(member = "length"))]
    pub length: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "angle"))]
    pub angle: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "time"))]
    pub time: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "frequency"))]
    pub frequency: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "resolution"))]
    pub resolution: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "flex"))]
    pub flex: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "percent"))]
    pub percent: Option<i32>,
    #[cfg_attr(rydshift, rydshift::host(member = "percentHint"))]
    pub percent_hint: Option<CssNumericBaseType>,
}

/// The enumeration `CSSMathOperator`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CssMathOperator {
    #[cfg_attr(rydshift, rydshift::host(value = "sum"))]
    Sum,
    #[cfg_attr(rydshift, rydshift::host(value = "product"))]
    Product,
    #[cfg_attr(rydshift, rydshift::host(value = "negate"))]
    Negate,
    #[cfg_attr(rydshift, rydshift::host(value = "invert"))]
    Invert,
    #[cfg_attr(rydshift, rydshift::host(value = "min"))]
    Min,
    #[cfg_attr(rydshift, rydshift::host(value = "max"))]
    Max,
    #[cfg_attr(rydshift, rydshift::host(value = "clamp"))]
    Clamp,
}

/// The dictionary `CSSMatrixComponentOptions`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct CssMatrixComponentOptions {
    #[cfg_attr(rydshift, rydshift::host(member = "is2D"))]
    pub is_2_d: Option<bool>,
}

/// The enumeration `CSSNumericBaseType`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CssNumericBaseType {
    #[cfg_attr(rydshift, rydshift::host(value = "length"))]
    Length,
    #[cfg_attr(rydshift, rydshift::host(value = "angle"))]
    Angle,
    #[cfg_attr(rydshift, rydshift::host(value = "time"))]
    Time,
    #[cfg_attr(rydshift, rydshift::host(value = "frequency"))]
    Frequency,
    #[cfg_attr(rydshift, rydshift::host(value = "resolution"))]
    Resolution,
    #[cfg_attr(rydshift, rydshift::host(value = "flex"))]
    Flex,
    #[cfg_attr(rydshift, rydshift::host(value = "percent"))]
    Percent,
}
