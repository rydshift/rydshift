// What `webdriver` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Navigator {
    /// `Navigator.webdriver`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "webdriver"))]
    pub fn webdriver(&self) -> bool {
        match self.absent {}
    }
}
