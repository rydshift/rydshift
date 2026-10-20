// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl SvgElement {
    /// `SVGElement.onauxclick`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onauxclick"))]
    pub fn onauxclick(&self, feature: crate::features::SvgElementOnauxclick) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.onauxclick`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.auxclick_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onauxclick"))]
    pub fn set_onauxclick(
        &self,
        feature: crate::features::SvgElementOnauxclick,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGElement.onbeforeinput`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforeinput"))]
    pub fn onbeforeinput(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onbeforeinput`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforeinput"))]
    pub fn set_onbeforeinput(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onbeforematch`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.beforematch_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onbeforematch"))]
    pub fn onbeforematch(&self, feature: crate::features::SvgElementOnbeforematch) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.onbeforematch`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.beforematch_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onbeforematch"))]
    pub fn set_onbeforematch(
        &self,
        feature: crate::features::SvgElementOnbeforematch,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGElement.onblur`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onblur"))]
    pub fn onblur(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onblur`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onblur"))]
    pub fn set_onblur(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onclick`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onclick"))]
    pub fn onclick(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onclick`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onclick"))]
    pub fn set_onclick(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}

impl SvgElement {
    /// `SVGElement.oncontextmenu`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "oncontextmenu"))]
    pub fn oncontextmenu(&self, feature: crate::features::SvgElementOncontextmenu) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `SVGElement.oncontextmenu`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "oncontextmenu"))]
    pub fn set_oncontextmenu(
        &self,
        feature: crate::features::SvgElementOncontextmenu,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `SVGElement.oncopy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "oncopy"))]
    pub fn oncopy(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.oncopy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "oncopy"))]
    pub fn set_oncopy(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.oncut`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "oncut"))]
    pub fn oncut(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.oncut`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "oncut"))]
    pub fn set_oncut(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.ondblclick`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "ondblclick"))]
    pub fn ondblclick(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.ondblclick`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "ondblclick"))]
    pub fn set_ondblclick(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `SVGElement.onerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }

    /// `SVGElement.onerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }
}
