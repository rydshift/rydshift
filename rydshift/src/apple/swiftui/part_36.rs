// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl EdgeInsets {
    /// `SwiftUI.EdgeInsets.magnitude`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "magnitude"))]
    pub fn magnitude(&self) -> f64 {
        match self.absent {}
    }

    /// `SwiftUI.EdgeInsets.negate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "negate()"))]
    pub fn negate(&mut self) {
        match self.absent {}
    }

    /// `SwiftUI.EdgeInsets.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top"))]
    pub fn top(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.EdgeInsets.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top", set))]
    pub fn set_top(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EdgeInsets.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading"))]
    pub fn leading(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.EdgeInsets.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading", set))]
    pub fn set_leading(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EdgeInsets.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom"))]
    pub fn bottom(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.EdgeInsets.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom", set))]
    pub fn set_bottom(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EdgeInsets.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailing"))]
    pub fn trailing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.EdgeInsets.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailing", set))]
    pub fn set_trailing(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl EdgeInsets {
    /// `SwiftUI.EdgeInsets.init(top:leading:bottom:trailing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(top:leading:bottom:trailing:)")
    )]
    pub fn with_top_leading_bottom_trailing(
        platform: Platform,
        top: f64,
        leading: f64,
        bottom: f64,
        trailing: f64,
    ) -> EdgeInsets {
        let _ = (top, leading, bottom, trailing);
        platform.never()
    }

    /// `SwiftUI.EdgeInsets.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> EdgeInsets {
        platform.never()
    }
}

/// `SwiftUI.Edge.Set`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Edge.Set"))]
pub struct EdgeSet {
    pub(crate) absent: Absent,
}

impl Clone for EdgeSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl EdgeSet {
    /// `SwiftUI.Edge.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> i8 {
        match self.absent {}
    }

    /// `SwiftUI.Edge.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: i8) -> EdgeSet {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.Edge.Set.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top"))]
    pub fn top(platform: Platform) -> EdgeSet {
        platform.never()
    }

    /// `SwiftUI.Edge.Set.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> EdgeSet {
        platform.never()
    }

    /// `SwiftUI.Edge.Set.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom"))]
    pub fn bottom(platform: Platform) -> EdgeSet {
        platform.never()
    }

    /// `SwiftUI.Edge.Set.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> EdgeSet {
        platform.never()
    }

    /// `SwiftUI.Edge.Set.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> EdgeSet {
        platform.never()
    }

    /// `SwiftUI.Edge.Set.horizontal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "horizontal"))]
    pub fn horizontal(platform: Platform) -> EdgeSet {
        platform.never()
    }

    /// `SwiftUI.Edge.Set.vertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "vertical"))]
    pub fn vertical(platform: Platform) -> EdgeSet {
        platform.never()
    }

    /// `SwiftUI.Edge.Set.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, e: Edge) -> EdgeSet {
        let _ = e;
        platform.never()
    }
}

/// `SwiftUI.EditActions`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.EditActions"))]
pub struct EditActions<Data> {
    pub(crate) absent: Absent,
    data: PhantomData<Data>,
}

impl<Data> Clone for EditActions<Data> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.data;
        match self.absent {}
    }
}

impl<Data> EditActions<Data> {
    /// `SwiftUI.EditActions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.EditActions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> EditActions<Data> {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.EditActions.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> EditActions<Data>
    where
        Data: Copy,
    {
        platform.never()
    }
}
