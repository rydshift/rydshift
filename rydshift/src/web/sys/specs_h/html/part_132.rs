// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Window {
    /// `Window.onclick`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onclick"))]
    pub fn set_onclick(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.oncontextmenu`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncontextmenu"))]
    pub fn oncontextmenu(
        &self,
        feature: crate::web::sys::features::WindowOncontextmenu,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.oncontextmenu`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.contextmenu_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncontextmenu"))]
    pub fn set_oncontextmenu(
        &self,
        feature: crate::web::sys::features::WindowOncontextmenu,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Window.oncopy`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncopy"))]
    pub fn oncopy(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.oncopy`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncopy"))]
    pub fn set_oncopy(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.oncut`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncut"))]
    pub fn oncut(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.oncut`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncut"))]
    pub fn set_oncut(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.ondblclick`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "ondblclick"))]
    pub fn ondblclick(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.ondblclick`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "ondblclick"))]
    pub fn set_ondblclick(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onerror`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onerror"))]
    pub fn onerror(&self) -> JsValue {
        match self.absent {}
    }
}

impl Window {
    /// `Window.onerror`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onerror"))]
    pub fn set_onerror(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onfocus`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onfocus"))]
    pub fn onfocus(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onfocus`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onfocus"))]
    pub fn set_onfocus(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.oninput`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oninput"))]
    pub fn oninput(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.oninput`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oninput"))]
    pub fn set_oninput(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onkeydown`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onkeydown"))]
    pub fn onkeydown(&self) -> JsValue {
        match self.absent {}
    }

    /// `Window.onkeydown`, written.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onkeydown"))]
    pub fn set_onkeydown(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `Window.onkeypress`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onkeypress"))]
    pub fn onkeypress(&self, feature: crate::web::sys::features::WindowOnkeypress) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Window.onkeypress`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.keypress_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onkeypress"))]
    pub fn set_onkeypress(
        &self,
        feature: crate::web::sys::features::WindowOnkeypress,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Window.onkeyup`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onkeyup"))]
    pub fn onkeyup(&self) -> JsValue {
        match self.absent {}
    }
}
