// What `css-shadow` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Element {
    /// `Element.part`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "part"))]
    pub fn part(&self) -> DomTokenList {
        match self.absent {}
    }
}
