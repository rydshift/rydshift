// What `resize-observer` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ResizeObserverSize {
    /// `ResizeObserverSize.inlineSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "inlineSize"))]
    pub fn inline_size(&self) -> f64 {
        match self.absent {}
    }

    /// `ResizeObserverSize.blockSize`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "blockSize"))]
    pub fn block_size(&self) -> f64 {
        match self.absent {}
    }
}

/// The dictionary `ResizeObserverOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct ResizeObserverOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "box"))]
    pub box_: Option<ResizeObserverBoxOptions>,
}

/// The enumeration `ResizeObserverBoxOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ResizeObserverBoxOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "border-box"))]
    BorderBox,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "content-box"))]
    ContentBox,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "device-pixel-content-box"))]
    DevicePixelContentBox,
}
