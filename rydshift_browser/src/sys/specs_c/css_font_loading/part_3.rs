// What `css-font-loading` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl FontFaceSet {
    /// `FontFaceSet.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "size"))]
    pub fn size(&self) -> u32 {
        match self.absent {}
    }

    /// `FontFaceSet.has`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "has"))]
    pub fn has(&self, value: &FontFace) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `FontFaceSet.values`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.FontFaceSet.values`).
    #[cfg_attr(rydshift, rydshift::host(method = "values"))]
    pub fn values(&self, feature: crate::features::FontFaceSetValues) -> Vec<FontFace> {
        let _ = feature;
        match self.absent {}
    }

    /// `FontFaceSet.add`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "add", throws))]
    pub fn add(&self, value: &FontFace) -> Result<FontFaceSet, InvalidModificationError> {
        let _ = value;
        match self.absent {}
    }

    /// `FontFaceSet.delete`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "delete"))]
    pub fn delete(&self, value: &FontFace) -> bool {
        let _ = value;
        match self.absent {}
    }

    /// `FontFaceSet.clear`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "clear"))]
    pub fn clear(&self) {
        match self.absent {}
    }

    /// `FontFaceSet.onloading`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FontFaceSet.loading_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onloading"))]
    pub fn onloading(&self, feature: crate::features::FontFaceSetOnloading) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `FontFaceSet.onloading`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FontFaceSet.loading_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onloading"))]
    pub fn set_onloading(
        &self,
        feature: crate::features::FontFaceSetOnloading,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `FontFaceSet.onloadingdone`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSet.loadingdone_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onloadingdone"))]
    pub fn onloadingdone(&self, feature: crate::features::FontFaceSetOnloadingdone) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `FontFaceSet.onloadingdone`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSet.loadingdone_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onloadingdone"))]
    pub fn set_onloadingdone(
        &self,
        feature: crate::features::FontFaceSetOnloadingdone,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl FontFaceSet {
    /// `FontFaceSet.onloadingerror`.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSet.loadingerror_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onloadingerror"))]
    pub fn onloadingerror(&self, feature: crate::features::FontFaceSetOnloadingerror) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `FontFaceSet.onloadingerror`, written.
    /// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.FontFaceSet.loadingerror_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onloadingerror"))]
    pub fn set_onloadingerror(
        &self,
        feature: crate::features::FontFaceSetOnloadingerror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `FontFaceSet.load`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "load", throws, promise))]
    pub fn load(&self, font: &str) -> Promised<Result<Vec<FontFace>, JsError>> {
        let _ = font;
        match self.absent {}
    }

    /// `FontFaceSet.load`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "load", throws, promise))]
    pub fn load_with_text(
        &self,
        font: &str,
        text: &str,
    ) -> Promised<Result<Vec<FontFace>, JsError>> {
        let _ = (font, text);
        match self.absent {}
    }

    /// `FontFaceSet.check`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "check", throws))]
    pub fn check(&self, font: &str) -> Result<bool, JsError> {
        let _ = font;
        match self.absent {}
    }

    /// `FontFaceSet.check`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(method = "check", throws))]
    pub fn check_with_text(&self, font: &str, text: &str) -> Result<bool, JsError> {
        let _ = (font, text);
        match self.absent {}
    }

    /// `FontFaceSet.ready`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ready", throws, promise))]
    pub fn ready(&self) -> Promised<Result<FontFaceSet, JsError>> {
        match self.absent {}
    }

    /// `FontFaceSet.status`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "status"))]
    pub fn status(&self) -> FontFaceSetLoadStatus {
        match self.absent {}
    }
}

impl Document {
    /// `Document.fonts`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "fonts"))]
    pub fn fonts(&self) -> FontFaceSet {
        match self.absent {}
    }
}

impl WorkerGlobalScope {
    /// `WorkerGlobalScope.fonts`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "fonts"))]
    pub fn fonts(&self) -> FontFaceSet {
        match self.absent {}
    }
}
