// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.anchors`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.anchors`).
    #[cfg_attr(rydshift, rydshift::host(getter = "anchors"))]
    pub fn anchors(&self, feature: crate::features::DocumentAnchors) -> HtmlCollection {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.applets`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.applets`).
    #[cfg_attr(rydshift, rydshift::host(getter = "applets"))]
    pub fn applets(&self, feature: crate::features::DocumentApplets) -> HtmlCollection {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.clear`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.clear`).
    #[cfg_attr(rydshift, rydshift::host(method = "clear"))]
    pub fn clear(&self, feature: crate::features::DocumentClear) {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.captureEvents`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.captureEvents`).
    #[cfg_attr(rydshift, rydshift::host(method = "captureEvents"))]
    pub fn capture_events(&self, feature: crate::features::DocumentCaptureEvents) {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.releaseEvents`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.releaseEvents`).
    #[cfg_attr(rydshift, rydshift::host(method = "releaseEvents"))]
    pub fn release_events(&self, feature: crate::features::DocumentReleaseEvents) {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.all`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.all`).
    #[cfg_attr(rydshift, rydshift::host(getter = "all"))]
    pub fn all(&self, feature: crate::features::DocumentAll) -> HtmlAllCollection {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.activeElement`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "activeElement"))]
    pub fn active_element(&self) -> Option<Element> {
        match self.absent {}
    }

    /// `Document.onauxclick`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onauxclick"))]
    pub fn onauxclick(&self, feature: crate::features::DocumentOnauxclick) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onauxclick`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onauxclick"))]
    pub fn set_onauxclick(
        &self,
        feature: crate::features::DocumentOnauxclick,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.onbeforeinput`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforeinput"))]
    pub fn onbeforeinput(&self) -> JsValue {
        match self.absent {}
    }
}

impl Document {
    /// `Document.onbeforeinput`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforeinput"))]
    pub fn set_onbeforeinput(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onbeforematch`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.beforematch_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforematch"))]
    pub fn onbeforematch(&self, feature: crate::features::DocumentOnbeforematch) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onbeforematch`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.beforematch_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforematch"))]
    pub fn set_onbeforematch(
        &self,
        feature: crate::features::DocumentOnbeforematch,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.onblur`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onblur"))]
    pub fn onblur(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onblur`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onblur"))]
    pub fn set_onblur(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.onclick`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onclick"))]
    pub fn onclick(&self) -> JsValue {
        match self.absent {}
    }

    /// `Document.onclick`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onclick"))]
    pub fn set_onclick(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Document.oncontextmenu`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "oncontextmenu"))]
    pub fn oncontextmenu(&self, feature: crate::features::DocumentOncontextmenu) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.oncontextmenu`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "oncontextmenu"))]
    pub fn set_oncontextmenu(
        &self,
        feature: crate::features::DocumentOncontextmenu,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.oncopy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "oncopy"))]
    pub fn oncopy(&self) -> JsValue {
        match self.absent {}
    }
}
