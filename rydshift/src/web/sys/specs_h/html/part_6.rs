// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgaElement {
    /// `SVGAElement.hreflang`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.hreflang`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hreflang"))]
    pub fn set_hreflang(
        &self,
        feature: crate::web::sys::features::SvgaElementHreflang,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGAElement.type`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "type"))]
    pub fn type_(&self, feature: crate::web::sys::features::SvgaElementType) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGAElement.type`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.SVGAElement.type`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "type"))]
    pub fn set_type_(&self, feature: crate::web::sys::features::SvgaElementType, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl Document {
    /// `Document.parseHTMLUnsafe`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.parseHTMLUnsafe_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Document.parseHTMLUnsafe", throws)
    )]
    pub fn parse_html_unsafe(
        scope: &Window,
        feature: crate::web::sys::features::DocumentParseHtmlUnsafe,
        html: TrustedHtmlOrString,
    ) -> Result<Document, JsError> {
        let _ = (feature, html);
        match scope.absent {}
    }

    /// `Document.parseHTMLUnsafe`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.parseHTMLUnsafe_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Document.parseHTMLUnsafe", throws)
    )]
    pub fn parse_html_unsafe_with_options(
        scope: &Window,
        feature: crate::web::sys::features::DocumentParseHtmlUnsafe,
        html: TrustedHtmlOrString,
        options: &ParseHtmlUnsafeOptions,
    ) -> Result<Document, JsError> {
        let _ = (feature, html, options);
        match scope.absent {}
    }

    /// `Document.parseHTML`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Document.parseHTML_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Document.parseHTML", throws)
    )]
    pub fn parse_html(
        scope: &Window,
        feature: crate::web::sys::features::DocumentParseHtml,
        html: &str,
    ) -> Result<Document, JsError> {
        let _ = (feature, html);
        match scope.absent {}
    }

    /// `Document.parseHTML`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Document.parseHTML_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "Document.parseHTML", throws)
    )]
    pub fn parse_html_with_options(
        scope: &Window,
        feature: crate::web::sys::features::DocumentParseHtml,
        html: &str,
        options: &SetHtmlOptions,
    ) -> Result<Document, JsError> {
        let _ = (feature, html, options);
        match scope.absent {}
    }

    /// `Document.location`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "location"))]
    pub fn location(&self) -> Option<Location> {
        match self.absent {}
    }

    /// `Document.domain`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.domain`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "domain"))]
    pub fn domain(&self, feature: crate::web::sys::features::DocumentDomain) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.domain`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.domain`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "domain", throws))]
    pub fn set_domain(
        &self,
        feature: crate::web::sys::features::DocumentDomain,
        value: &str,
    ) -> Result<(), SecurityError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.referrer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "referrer"))]
    pub fn referrer(&self) -> String {
        match self.absent {}
    }

    /// `Document.cookie`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "cookie"))]
    pub fn cookie(&self) -> String {
        match self.absent {}
    }

    /// `Document.cookie`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "cookie"))]
    pub fn set_cookie(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}
