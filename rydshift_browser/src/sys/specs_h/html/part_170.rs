// What `html` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl HtmlMarqueeElement {
    /// `HTMLMarqueeElement.loop`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.loop`).
    #[cfg_attr(rydshift, rydshift::host(getter = "loop"))]
    pub fn loop_(&self, feature: crate::features::HtmlMarqueeElementLoop) -> i32 {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMarqueeElement.loop`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.loop`).
    #[cfg_attr(rydshift, rydshift::host(setter = "loop"))]
    pub fn set_loop_(&self, feature: crate::features::HtmlMarqueeElementLoop, value: i32) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMarqueeElement.scrollAmount`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.scrollAmount`).
    #[cfg_attr(rydshift, rydshift::host(getter = "scrollAmount"))]
    pub fn scroll_amount(&self, feature: crate::features::HtmlMarqueeElementScrollAmount) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMarqueeElement.scrollAmount`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.scrollAmount`).
    #[cfg_attr(rydshift, rydshift::host(setter = "scrollAmount"))]
    pub fn set_scroll_amount(
        &self,
        feature: crate::features::HtmlMarqueeElementScrollAmount,
        value: u32,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMarqueeElement.scrollDelay`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.scrollDelay`).
    #[cfg_attr(rydshift, rydshift::host(getter = "scrollDelay"))]
    pub fn scroll_delay(&self, feature: crate::features::HtmlMarqueeElementScrollDelay) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMarqueeElement.scrollDelay`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.scrollDelay`).
    #[cfg_attr(rydshift, rydshift::host(setter = "scrollDelay"))]
    pub fn set_scroll_delay(
        &self,
        feature: crate::features::HtmlMarqueeElementScrollDelay,
        value: u32,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMarqueeElement.trueSpeed`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.trueSpeed`).
    #[cfg_attr(rydshift, rydshift::host(getter = "trueSpeed"))]
    pub fn true_speed(&self, feature: crate::features::HtmlMarqueeElementTrueSpeed) -> bool {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMarqueeElement.trueSpeed`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.trueSpeed`).
    #[cfg_attr(rydshift, rydshift::host(setter = "trueSpeed"))]
    pub fn set_true_speed(
        &self,
        feature: crate::features::HtmlMarqueeElementTrueSpeed,
        value: bool,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMarqueeElement.vspace`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.vspace`).
    #[cfg_attr(rydshift, rydshift::host(getter = "vspace"))]
    pub fn vspace(&self, feature: crate::features::HtmlMarqueeElementVspace) -> u32 {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMarqueeElement.vspace`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.vspace`).
    #[cfg_attr(rydshift, rydshift::host(setter = "vspace"))]
    pub fn set_vspace(&self, feature: crate::features::HtmlMarqueeElementVspace, value: u32) {
        let _ = (feature, value);
        match self.absent {}
    }
}

impl HtmlMarqueeElement {
    /// `HTMLMarqueeElement.width`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.width`).
    #[cfg_attr(rydshift, rydshift::host(getter = "width"))]
    pub fn width(&self, feature: crate::features::HtmlMarqueeElementWidth) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `HTMLMarqueeElement.width`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.width`).
    #[cfg_attr(rydshift, rydshift::host(setter = "width"))]
    pub fn set_width(&self, feature: crate::features::HtmlMarqueeElementWidth, value: &str) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `HTMLMarqueeElement.start`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.start`).
    #[cfg_attr(rydshift, rydshift::host(method = "start"))]
    pub fn start(&self) {
        match self.absent {}
    }

    /// `HTMLMarqueeElement.stop`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLMarqueeElement.stop`).
    #[cfg_attr(rydshift, rydshift::host(method = "stop"))]
    pub fn stop(&self) {
        match self.absent {}
    }
}
