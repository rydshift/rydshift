// What `get-installed-related-apps` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.getInstalledRelatedApps`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.getInstalledRelatedApps`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "getInstalledRelatedApps", throws, promise)
    )]
    pub fn get_installed_related_apps(
        &self,
        feature: crate::web::sys::features::NavigatorGetInstalledRelatedApps,
    ) -> Promised<Result<Vec<RelatedApplication>, JsError>> {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `RelatedApplication`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct RelatedApplication {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "platform"))]
    pub platform: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "url"))]
    pub url: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "id"))]
    pub id: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "version"))]
    pub version: Option<String>,
}
