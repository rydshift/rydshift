// What `web-share` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.share`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.share`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "share", throws, promise))]
    pub fn share(
        &self,
        feature: crate::web::sys::features::NavigatorShare,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Navigator.share`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.share`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "share", throws, promise))]
    pub fn share_with_data(
        &self,
        feature: crate::web::sys::features::NavigatorShare,
        data: &ShareData,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, data);
        match self.absent {}
    }

    /// `Navigator.canShare`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.canShare`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "canShare"))]
    pub fn can_share(&self, feature: crate::web::sys::features::NavigatorCanShare) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Navigator.canShare`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.canShare`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "canShare"))]
    pub fn can_share_with_data(
        &self,
        feature: crate::web::sys::features::NavigatorCanShare,
        data: &ShareData,
    ) -> bool {
        let _ = (feature, data);
        match self.absent {}
    }
}

/// The dictionary `ShareData`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ShareData {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "files"))]
    pub files:
        Option<crate::web::host::Detected<crate::web::sys::features::ShareDataFiles, Vec<File>>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "title"))]
    pub title: Option<String>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "text"))]
    pub text: Option<crate::web::host::Detected<crate::web::sys::features::ShareDataText, String>>,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "url"))]
    pub url: Option<String>,
}
