// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlInputElement {
    /// `HTMLInputElement.accept`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "accept"))]
    pub fn accept(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.accept`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "accept"))]
    pub fn set_accept(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.alpha`.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.alpha`).
    #[cfg_attr(rydshift, rydshift::host(getter = "alpha"))]
    pub fn alpha(&self, feature: crate::features::HtmlInputElementAlpha) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLInputElement.alpha`, written.
    /// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.alpha`).
    #[cfg_attr(rydshift, rydshift::host(setter = "alpha"))]
    pub fn set_alpha(&self, feature: crate::features::HtmlInputElementAlpha, value: bool) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLInputElement.alt`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "alt"))]
    pub fn alt(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.alt`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "alt"))]
    pub fn set_alt(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.autocomplete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "autocomplete"))]
    pub fn autocomplete(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.autocomplete`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "autocomplete"))]
    pub fn set_autocomplete(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.defaultChecked`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "defaultChecked"))]
    pub fn default_checked(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLInputElement.defaultChecked`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "defaultChecked"))]
    pub fn set_default_checked(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlInputElement {
    /// `HTMLInputElement.checked`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "checked"))]
    pub fn checked(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLInputElement.checked`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "checked"))]
    pub fn set_checked(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.colorSpace`.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.colorSpace`).
    #[cfg_attr(rydshift, rydshift::host(getter = "colorSpace"))]
    pub fn color_space(&self, feature: crate::features::HtmlInputElementColorSpace) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLInputElement.colorSpace`, written.
    /// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLInputElement.colorSpace`).
    #[cfg_attr(rydshift, rydshift::host(setter = "colorSpace"))]
    pub fn set_color_space(
        &self,
        feature: crate::features::HtmlInputElementColorSpace,
        value: &str,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLInputElement.dirName`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "dirName"))]
    pub fn dir_name(&self) -> String {
        match self.absent {}
    }

    /// `HTMLInputElement.dirName`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "dirName"))]
    pub fn set_dir_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.disabled`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "disabled"))]
    pub fn disabled(&self) -> bool {
        match self.absent {}
    }

    /// `HTMLInputElement.disabled`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "disabled"))]
    pub fn set_disabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLInputElement.form`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "form"))]
    pub fn form(&self) -> Option<HtmlFormElement> {
        match self.absent {}
    }

    /// `HTMLInputElement.files`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "files"))]
    pub fn files(&self) -> Option<FileList> {
        match self.absent {}
    }
}
