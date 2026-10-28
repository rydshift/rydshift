// What `private-click-measurement` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlAnchorElement {
    /// `HTMLAnchorElement.attributionSourceId`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.attributionSourceId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "attributionSourceId"))]
    pub fn attribution_source_id(
        &self,
        feature: crate::web::sys::features::HtmlAnchorElementAttributionSourceId,
    ) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLAnchorElement.attributionSourceId`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLAnchorElement.attributionSourceId`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "attributionSourceId"))]
    pub fn set_attribution_source_id(
        &self,
        feature: crate::web::sys::features::HtmlAnchorElementAttributionSourceId,
        value: u32,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
