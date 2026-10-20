// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.parseHTMLUnsafe`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.parseHTMLUnsafe_static`).
    #[cfg_attr(
        rydshift,
        rydshift::host(static_method = "Document.parseHTMLUnsafe", throws)
    )]
    pub fn parse_html_unsafe(
        scope: &Window,
        feature: crate::features::DocumentParseHtmlUnsafe,
        html: TrustedHtmlOrString,
    ) -> Result<Document, JsError> {
        let _ = (feature, html);
        match scope.absent {}
    }

    /// `Document.parseHTMLUnsafe`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.parseHTMLUnsafe_static`).
    #[cfg_attr(
        rydshift,
        rydshift::host(static_method = "Document.parseHTMLUnsafe", throws)
    )]
    pub fn parse_html_unsafe_with_options(
        scope: &Window,
        feature: crate::features::DocumentParseHtmlUnsafe,
        html: TrustedHtmlOrString,
        options: &ParseHtmlUnsafeOptions,
    ) -> Result<Document, JsError> {
        let _ = (feature, html, options);
        match scope.absent {}
    }

    /// `Document.parseHTML`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Document.parseHTML_static`).
    #[cfg_attr(rydshift, rydshift::host(static_method = "Document.parseHTML", throws))]
    pub fn parse_html(
        scope: &Window,
        feature: crate::features::DocumentParseHtml,
        html: &str,
    ) -> Result<Document, JsError> {
        let _ = (feature, html);
        match scope.absent {}
    }

    /// `Document.parseHTML`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Document.parseHTML_static`).
    #[cfg_attr(rydshift, rydshift::host(static_method = "Document.parseHTML", throws))]
    pub fn parse_html_with_options(
        scope: &Window,
        feature: crate::features::DocumentParseHtml,
        html: &str,
        options: &SetHtmlOptions,
    ) -> Result<Document, JsError> {
        let _ = (feature, html, options);
        match scope.absent {}
    }

    /// `Document.location`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "location"))]
    pub fn location(&self) -> Option<Location> {
        match self.absent {}
    }

    /// `Document.domain`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.domain`).
    #[cfg_attr(rydshift, rydshift::host(getter = "domain"))]
    pub fn domain(&self, feature: crate::features::DocumentDomain) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.domain`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.domain`).
    #[cfg_attr(rydshift, rydshift::host(setter = "domain", throws))]
    pub fn set_domain(
        &self,
        feature: crate::features::DocumentDomain,
        value: &str,
    ) -> Result<(), SecurityError> {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.referrer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "referrer"))]
    pub fn referrer(&self) -> String {
        match self.absent {}
    }

    /// `Document.cookie`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "cookie"))]
    pub fn cookie(&self) -> String {
        match self.absent {}
    }

    /// `Document.cookie`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "cookie"))]
    pub fn set_cookie(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

impl Document {
    /// `Document.lastModified`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "lastModified"))]
    pub fn last_modified(&self) -> String {
        match self.absent {}
    }

    /// `Document.readyState`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "readyState"))]
    pub fn ready_state(&self) -> DocumentReadyState {
        match self.absent {}
    }

    /// `Document.title`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// `Document.title`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "title"))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.dir`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "dir"))]
    pub fn dir(&self) -> String {
        match self.absent {}
    }

    /// `Document.dir`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "dir"))]
    pub fn set_dir(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.body`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "body"))]
    pub fn body(&self) -> Option<HtmlElement> {
        match self.absent {}
    }

    /// `Document.body`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "body", throws))]
    pub fn set_body(&self, value: Option<&HtmlElement>) -> Result<(), DocumentSetBodyError> {
        let _ = value;
        match self.absent {}
    }

    /// `Document.head`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "head"))]
    pub fn head(&self) -> Option<HtmlHeadElement> {
        match self.absent {}
    }

    /// `Document.images`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "images"))]
    pub fn images(&self) -> HtmlCollection {
        match self.absent {}
    }
}
