// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlElement {
    /// `HTMLElement.onbeforeinput`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforeinput"))]
    pub fn onbeforeinput(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onbeforeinput`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforeinput"))]
    pub fn set_onbeforeinput(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onbeforematch`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.beforematch_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforematch"))]
    pub fn onbeforematch(&self, feature: crate::features::HtmlElementOnbeforematch) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.onbeforematch`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.beforematch_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforematch"))]
    pub fn set_onbeforematch(
        &self,
        feature: crate::features::HtmlElementOnbeforematch,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLElement.onbeforetoggle`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.beforetoggle_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforetoggle"))]
    pub fn onbeforetoggle(&self, feature: crate::features::HtmlElementOnbeforetoggle) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.onbeforetoggle`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.beforetoggle_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforetoggle"))]
    pub fn set_onbeforetoggle(
        &self,
        feature: crate::features::HtmlElementOnbeforetoggle,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLElement.onblur`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onblur"))]
    pub fn onblur(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onblur`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onblur"))]
    pub fn set_onblur(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.onchange`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onchange"))]
    pub fn onchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onchange`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onchange"))]
    pub fn set_onchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl HtmlElement {
    /// `HTMLElement.onclick`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onclick"))]
    pub fn onclick(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.onclick`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onclick"))]
    pub fn set_onclick(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.oncommand`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.command_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "oncommand"))]
    pub fn oncommand(&self, feature: crate::features::HtmlElementOncommand) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.oncommand`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLElement.command_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "oncommand"))]
    pub fn set_oncommand(
        &self,
        feature: crate::features::HtmlElementOncommand,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLElement.oncontextmenu`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "oncontextmenu"))]
    pub fn oncontextmenu(&self, feature: crate::features::HtmlElementOncontextmenu) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLElement.oncontextmenu`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "oncontextmenu"))]
    pub fn set_oncontextmenu(
        &self,
        feature: crate::features::HtmlElementOncontextmenu,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLElement.oncopy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "oncopy"))]
    pub fn oncopy(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.oncopy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "oncopy"))]
    pub fn set_oncopy(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `HTMLElement.oncut`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "oncut"))]
    pub fn oncut(&self) -> JsValue {
        match self.absent {}
    }

    /// `HTMLElement.oncut`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "oncut"))]
    pub fn set_oncut(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
