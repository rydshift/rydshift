// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSDirectionalEdgeInsets`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSDirectionalEdgeInsets")
)]
pub struct NsDirectionalEdgeInsets {
    pub(crate) absent: Absent,
}

impl Clone for NsDirectionalEdgeInsets {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDirectionalEdgeInsets {
    /// `AppKit.NSDirectionalEdgeInsets.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDirectionalEdgeInsets {
        platform.never()
    }

    /// `AppKit.NSDirectionalEdgeInsets.init(top:leading:bottom:trailing:)`.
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
    ) -> NsDirectionalEdgeInsets {
        let _ = (top, leading, bottom, trailing);
        platform.never()
    }

    /// `AppKit.NSDirectionalEdgeInsets.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top"))]
    pub fn top(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSDirectionalEdgeInsets.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top", set))]
    pub fn set_top(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDirectionalEdgeInsets.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading"))]
    pub fn leading(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSDirectionalEdgeInsets.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading", set))]
    pub fn set_leading(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDirectionalEdgeInsets.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom"))]
    pub fn bottom(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSDirectionalEdgeInsets.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom", set))]
    pub fn set_bottom(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDirectionalEdgeInsets.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailing"))]
    pub fn trailing(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSDirectionalEdgeInsets.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailing", set))]
    pub fn set_trailing(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

/// `AppKit.NSDirectionalRectEdge`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSDirectionalRectEdge")
)]
pub struct NsDirectionalRectEdge {
    pub(crate) absent: Absent,
}

impl Clone for NsDirectionalRectEdge {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDirectionalRectEdge {
    /// `AppKit.NSDirectionalRectEdge.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top"))]
    pub fn top(platform: Platform) -> NsDirectionalRectEdge {
        platform.never()
    }

    /// `AppKit.NSDirectionalRectEdge.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> NsDirectionalRectEdge {
        platform.never()
    }

    /// `AppKit.NSDirectionalRectEdge.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom"))]
    pub fn bottom(platform: Platform) -> NsDirectionalRectEdge {
        platform.never()
    }

    /// `AppKit.NSDirectionalRectEdge.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> NsDirectionalRectEdge {
        platform.never()
    }

    /// `AppKit.NSDirectionalRectEdge.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> NsDirectionalRectEdge {
        platform.never()
    }
}

/// `AppKit.NSDisplayGamut`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSDisplayGamut"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsDisplayGamut {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sRGB"))]
    SRgb,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "p3"))]
    P3,
}

/// `AppKit.NSDockTile`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSDockTile"))]
pub struct NsDockTile {
    pub(crate) absent: Absent,
}

impl Clone for NsDockTile {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDockTile {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDockTile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDockTile> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDockTile) -> bool {
        let _ = other;
        match self.absent {}
    }
}
