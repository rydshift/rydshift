// What `css-counter-styles` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSSCounterStyleRule`: [MDN](https://developer.mozilla.org/docs/Web/API/CSSCounterStyleRule).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CSSCounterStyleRule"))]
pub struct CssCounterStyleRule {
    pub(in crate::web::sys) parent: CssRule,
}

impl std::ops::Deref for CssCounterStyleRule {
    type Target = CssRule;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &CssRule {
        &self.parent
    }
}

impl Clone for CssCounterStyleRule {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CssCounterStyleRule {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CssCounterStyleRule {}

impl Handle for CssCounterStyleRule {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CssCounterStyleRule {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CSSCounterStyleRule"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CssCounterStyleRule {
    /// `CSSCounterStyleRule.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `CSSCounterStyleRule.name`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSCounterStyleRule.system`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "system"))]
    pub fn system(&self) -> String {
        match self.absent {}
    }

    /// `CSSCounterStyleRule.system`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "system"))]
    pub fn set_system(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSCounterStyleRule.symbols`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "symbols"))]
    pub fn symbols(&self) -> String {
        match self.absent {}
    }

    /// `CSSCounterStyleRule.symbols`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "symbols"))]
    pub fn set_symbols(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSCounterStyleRule.additiveSymbols`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "additiveSymbols"))]
    pub fn additive_symbols(&self) -> String {
        match self.absent {}
    }

    /// `CSSCounterStyleRule.additiveSymbols`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "additiveSymbols"))]
    pub fn set_additive_symbols(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSCounterStyleRule.negative`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "negative"))]
    pub fn negative(&self) -> String {
        match self.absent {}
    }

    /// `CSSCounterStyleRule.negative`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "negative"))]
    pub fn set_negative(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl CssCounterStyleRule {
    /// `CSSCounterStyleRule.prefix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "prefix"))]
    pub fn prefix(&self) -> String {
        match self.absent {}
    }

    /// `CSSCounterStyleRule.prefix`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "prefix"))]
    pub fn set_prefix(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSCounterStyleRule.suffix`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "suffix"))]
    pub fn suffix(&self) -> String {
        match self.absent {}
    }

    /// `CSSCounterStyleRule.suffix`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "suffix"))]
    pub fn set_suffix(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSCounterStyleRule.range`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "range"))]
    pub fn range(&self) -> String {
        match self.absent {}
    }

    /// `CSSCounterStyleRule.range`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "range"))]
    pub fn set_range(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSCounterStyleRule.pad`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pad"))]
    pub fn pad(&self) -> String {
        match self.absent {}
    }

    /// `CSSCounterStyleRule.pad`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "pad"))]
    pub fn set_pad(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `CSSCounterStyleRule.speakAs`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "speakAs"))]
    pub fn speak_as(&self) -> String {
        match self.absent {}
    }

    /// `CSSCounterStyleRule.speakAs`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "speakAs"))]
    pub fn set_speak_as(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
