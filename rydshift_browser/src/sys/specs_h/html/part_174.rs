// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl MathMlElement {
    /// `MathMLElement.onauxclick`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onauxclick"))]
    pub fn onauxclick(&self, feature: crate::features::MathMlElementOnauxclick) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.onauxclick`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onauxclick"))]
    pub fn set_onauxclick(
        &self,
        feature: crate::features::MathMlElementOnauxclick,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.onbeforeinput`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforeinput"))]
    pub fn onbeforeinput(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onbeforeinput`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforeinput"))]
    pub fn set_onbeforeinput(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onbeforematch`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.beforematch_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforematch"))]
    pub fn onbeforematch(&self, feature: crate::features::MathMlElementOnbeforematch) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.onbeforematch`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.beforematch_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforematch"))]
    pub fn set_onbeforematch(
        &self,
        feature: crate::features::MathMlElementOnbeforematch,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.onblur`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onblur"))]
    pub fn onblur(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onblur`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onblur"))]
    pub fn set_onblur(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onclick`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onclick"))]
    pub fn onclick(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onclick`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onclick"))]
    pub fn set_onclick(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl MathMlElement {
    /// `MathMLElement.oncontextmenu`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "oncontextmenu"))]
    pub fn oncontextmenu(&self, feature: crate::features::MathMlElementOncontextmenu) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `MathMLElement.oncontextmenu`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "oncontextmenu"))]
    pub fn set_oncontextmenu(
        &self,
        feature: crate::features::MathMlElementOncontextmenu,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `MathMLElement.oncopy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "oncopy"))]
    pub fn oncopy(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.oncopy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "oncopy"))]
    pub fn set_oncopy(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.oncut`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "oncut"))]
    pub fn oncut(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.oncut`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "oncut"))]
    pub fn set_oncut(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.ondblclick`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ondblclick"))]
    pub fn ondblclick(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.ondblclick`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ondblclick"))]
    pub fn set_ondblclick(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `MathMLElement.onfocus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onfocus"))]
    pub fn onfocus(&self) -> JsValue {
        match self.absent {}
    }

    /// `MathMLElement.onfocus`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onfocus"))]
    pub fn set_onfocus(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
