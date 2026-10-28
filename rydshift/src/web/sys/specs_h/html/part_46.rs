// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlImageElement {
    /// `HTMLImageElement.decode`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "decode", throws, promise))]
    pub fn decode(&self) -> Promised<Result<(), EncodingError>> {
        match self.absent {}
    }

    /// `HTMLImageElement.name`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "name"))]
    pub fn name(&self, feature: crate::web::sys::features::HtmlImageElementName) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.name`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.name`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "name"))]
    pub fn set_name(&self, feature: crate::web::sys::features::HtmlImageElementName, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLImageElement.lowsrc`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.lowsrc`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "lowsrc"))]
    pub fn lowsrc(&self, feature: crate::web::sys::features::HtmlImageElementLowsrc) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.lowsrc`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.lowsrc`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "lowsrc"))]
    pub fn set_lowsrc(
        &self,
        feature: crate::web::sys::features::HtmlImageElementLowsrc,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLImageElement.align`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "align"))]
    pub fn align(&self, feature: crate::web::sys::features::HtmlImageElementAlign) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.align`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.align`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "align"))]
    pub fn set_align(
        &self,
        feature: crate::web::sys::features::HtmlImageElementAlign,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLImageElement.hspace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.hspace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "hspace"))]
    pub fn hspace(&self, feature: crate::web::sys::features::HtmlImageElementHspace) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.hspace`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.hspace`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "hspace"))]
    pub fn set_hspace(
        &self,
        feature: crate::web::sys::features::HtmlImageElementHspace,
        value: u32,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLImageElement.vspace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.vspace`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "vspace"))]
    pub fn vspace(&self, feature: crate::web::sys::features::HtmlImageElementVspace) -> u32 {
        let _ = feature;
        match self.absent {}
    }
}

impl HtmlImageElement {
    /// `HTMLImageElement.vspace`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.vspace`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "vspace"))]
    pub fn set_vspace(
        &self,
        feature: crate::web::sys::features::HtmlImageElementVspace,
        value: u32,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLImageElement.longDesc`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.longDesc`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "longDesc"))]
    pub fn long_desc(
        &self,
        feature: crate::web::sys::features::HtmlImageElementLongDesc,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.longDesc`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.longDesc`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "longDesc"))]
    pub fn set_long_desc(
        &self,
        feature: crate::web::sys::features::HtmlImageElementLongDesc,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLImageElement.border`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.border`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "border"))]
    pub fn border(&self, feature: crate::web::sys::features::HtmlImageElementBorder) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLImageElement.border`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLImageElement.border`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "border"))]
    pub fn set_border(
        &self,
        feature: crate::web::sys::features::HtmlImageElementBorder,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
