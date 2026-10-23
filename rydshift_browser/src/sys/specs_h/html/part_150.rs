// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.userActivation`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "userActivation"))]
    pub fn user_activation(&self) -> UserActivation {
        match self.absent {}
    }

    /// `Navigator.appCodeName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "appCodeName", throws))]
    pub fn app_code_name(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `Navigator.appName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "appName"))]
    pub fn app_name(&self) -> String {
        match self.absent {}
    }

    /// `Navigator.appVersion`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "appVersion"))]
    pub fn app_version(&self) -> String {
        match self.absent {}
    }

    /// `Navigator.platform`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "platform", throws))]
    pub fn platform(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `Navigator.product`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "product"))]
    pub fn product(&self) -> String {
        match self.absent {}
    }

    /// `Navigator.productSub`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "productSub"))]
    pub fn product_sub(&self) -> String {
        match self.absent {}
    }

    /// `Navigator.userAgent`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "userAgent", throws))]
    pub fn user_agent(&self) -> Result<String, JsError> {
        match self.absent {}
    }

    /// `Navigator.vendor`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "vendor"))]
    pub fn vendor(&self) -> String {
        match self.absent {}
    }

    /// `Navigator.vendorSub`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "vendorSub"))]
    pub fn vendor_sub(&self) -> String {
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.taintEnabled`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.taintEnabled`).
    #[cfg_attr(rydshift, rydshift::host(method = "taintEnabled"))]
    pub fn taint_enabled(&self, feature: crate::features::NavigatorTaintEnabled) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Navigator.oscpu`.
    /// Shipped by Gecko, not by every engine (browser-compat-data `api.Navigator.oscpu`).
    #[cfg_attr(rydshift, rydshift::host(getter = "oscpu"))]
    pub fn oscpu(&self, feature: crate::features::NavigatorOscpu) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `Navigator.language`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "language"))]
    pub fn language(&self) -> String {
        match self.absent {}
    }

    /// `Navigator.languages`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "languages"))]
    pub fn languages(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Navigator.onLine`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onLine"))]
    pub fn on_line(&self) -> bool {
        match self.absent {}
    }

    /// `Navigator.registerProtocolHandler`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Navigator.registerProtocolHandler`).
    #[cfg_attr(rydshift, rydshift::host(method = "registerProtocolHandler", throws))]
    pub fn register_protocol_handler(
        &self,
        feature: crate::features::NavigatorRegisterProtocolHandler,
        scheme: &str,
        url: &str,
    ) -> Result<(), NavigatorRegisterProtocolHandlerError> {
        let _ = (feature, scheme, url);
        match self.absent {}
    }

    /// `Navigator.unregisterProtocolHandler`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.Navigator.unregisterProtocolHandler`).
    #[cfg_attr(rydshift, rydshift::host(method = "unregisterProtocolHandler", throws))]
    pub fn unregister_protocol_handler(
        &self,
        feature: crate::features::NavigatorUnregisterProtocolHandler,
        scheme: &str,
        url: &str,
    ) -> Result<(), NavigatorUnregisterProtocolHandlerError> {
        let _ = (feature, scheme, url);
        match self.absent {}
    }

    /// `Navigator.cookieEnabled`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Navigator.cookieEnabled`).
    #[cfg_attr(rydshift, rydshift::host(getter = "cookieEnabled"))]
    pub fn cookie_enabled(&self, feature: crate::features::NavigatorCookieEnabled) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `Navigator.plugins`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "plugins", throws))]
    pub fn plugins(&self) -> Result<PluginArray, JsError> {
        match self.absent {}
    }

    /// `Navigator.mimeTypes`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "mimeTypes", throws))]
    pub fn mime_types(&self) -> Result<MimeTypeArray, JsError> {
        match self.absent {}
    }
}

impl Navigator {
    /// `Navigator.javaEnabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "javaEnabled"))]
    pub fn java_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `Navigator.pdfViewerEnabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "pdfViewerEnabled"))]
    pub fn pdf_viewer_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `Navigator.hardwareConcurrency`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "hardwareConcurrency"))]
    pub fn hardware_concurrency(&self) -> u64 {
        match self.absent {}
    }
}
