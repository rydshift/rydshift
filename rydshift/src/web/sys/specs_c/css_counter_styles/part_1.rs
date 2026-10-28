// What `css-counter-styles` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl CssCounterStyleRule {
    /// `CSSCounterStyleRule.fallback`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "fallback"))]
    pub fn fallback(&self) -> String {
        match self.absent {}
    }

    /// `CSSCounterStyleRule.fallback`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "fallback"))]
    pub fn set_fallback(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl CssRule {
    /// `CSSRule.COUNTER_STYLE_RULE`.
    pub const COUNTER_STYLE_RULE: u16 = 11;
}
