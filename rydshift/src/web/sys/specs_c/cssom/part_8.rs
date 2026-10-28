// What `cssom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.styleSheets`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "styleSheets"))]
    pub fn style_sheets(&self) -> StyleSheetList {
        match self.absent {}
    }

    /// `Document.adoptedStyleSheets`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "adoptedStyleSheets", throws))]
    pub fn adopted_style_sheets(&self) -> Result<Vec<CssStyleSheet>, NotAllowedError> {
        match self.absent {}
    }

    /// `Document.adoptedStyleSheets`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "adoptedStyleSheets", throws))]
    pub fn set_adopted_style_sheets(&self, value: &[CssStyleSheet]) -> Result<(), NotAllowedError> {
        let _ = value;
        match self.absent {}
    }
}

impl ShadowRoot {
    /// `ShadowRoot.styleSheets`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "styleSheets"))]
    pub fn style_sheets(&self) -> StyleSheetList {
        match self.absent {}
    }

    /// `ShadowRoot.adoptedStyleSheets`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "adoptedStyleSheets", throws))]
    pub fn adopted_style_sheets(&self) -> Result<Vec<CssStyleSheet>, NotAllowedError> {
        match self.absent {}
    }

    /// `ShadowRoot.adoptedStyleSheets`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "adoptedStyleSheets", throws))]
    pub fn set_adopted_style_sheets(&self, value: &[CssStyleSheet]) -> Result<(), NotAllowedError> {
        let _ = value;
        match self.absent {}
    }
}

impl ProcessingInstruction {
    /// `ProcessingInstruction.sheet`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sheet"))]
    pub fn sheet(&self) -> Option<CssStyleSheet> {
        match self.absent {}
    }
}

impl HtmlElement {
    /// `HTMLElement.style`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "style"))]
    pub fn style(&self) -> CssStyleDeclaration {
        match self.absent {}
    }
}

impl HtmlLinkElement {
    /// `HTMLLinkElement.sheet`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sheet"))]
    pub fn sheet(&self) -> Option<CssStyleSheet> {
        match self.absent {}
    }
}

impl HtmlStyleElement {
    /// `HTMLStyleElement.sheet`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "sheet"))]
    pub fn sheet(&self) -> Option<CssStyleSheet> {
        match self.absent {}
    }
}

impl Window {
    /// `Window.getComputedStyle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getComputedStyle"))]
    pub fn get_computed_style(&self, elt: &Element) -> CssStyleDeclaration {
        let _ = elt;
        match self.absent {}
    }

    /// `Window.getComputedStyle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getComputedStyle"))]
    pub fn get_computed_style_with_pseudo_elt(
        &self,
        elt: &Element,
        pseudo_elt: Option<&str>,
    ) -> CssStyleDeclaration {
        let _ = (elt, pseudo_elt);
        match self.absent {}
    }
}

impl MathMlElement {
    /// `MathMLElement.style`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "style"))]
    pub fn style(&self) -> CssStyleDeclaration {
        match self.absent {}
    }
}

/// The dictionary `CSSStyleSheetInit`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct CssStyleSheetInit {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "baseURL"))]
    pub base_url: Option<
        crate::web::host::Detected<
            crate::web::sys::features::CssStyleSheetInitBaseUrl,
            Option<String>,
        >,
    >,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "media"))]
    pub media: Option<MediaListOrString>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "disabled"))]
    pub disabled: Option<bool>,
}
