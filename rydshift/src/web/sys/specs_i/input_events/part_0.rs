// What `input-events` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl InputEvent {
    /// `InputEvent.dataTransfer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "dataTransfer"))]
    pub fn data_transfer(&self) -> Option<DataTransfer> {
        match self.absent {}
    }

    /// `InputEvent.getTargetRanges`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTargetRanges"))]
    pub fn get_target_ranges(&self) -> Vec<StaticRange> {
        match self.absent {}
    }
}
