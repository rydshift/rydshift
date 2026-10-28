// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSDirectionalEdgeInsets`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(record = "AppKit.NSDirectionalEdgeInsets")
)]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct NsDirectionalEdgeInsets {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "top"))]
    pub top: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "leading"))]
    pub leading: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "bottom"))]
    pub bottom: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "trailing"))]
    pub trailing: f64,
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
}

/// `AppKit.NSDirectionalRectEdge`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSDirectionalRectEdge", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDirectionalRectEdge(pub usize);

impl std::ops::BitOr for NsDirectionalRectEdge {
    type Output = NsDirectionalRectEdge;

    fn bitor(self, other: NsDirectionalRectEdge) -> NsDirectionalRectEdge {
        NsDirectionalRectEdge(self.0 | other.0)
    }
}

impl NsDirectionalRectEdge {
    /// `AppKit.NSDirectionalRectEdge.top`.
    pub const TOP: NsDirectionalRectEdge = NsDirectionalRectEdge(1);

    /// `AppKit.NSDirectionalRectEdge.leading`.
    pub const LEADING: NsDirectionalRectEdge = NsDirectionalRectEdge(2);

    /// `AppKit.NSDirectionalRectEdge.bottom`.
    pub const BOTTOM: NsDirectionalRectEdge = NsDirectionalRectEdge(4);

    /// `AppKit.NSDirectionalRectEdge.trailing`.
    pub const TRAILING: NsDirectionalRectEdge = NsDirectionalRectEdge(8);

    /// `AppKit.NSDirectionalRectEdge.all`.
    pub const ALL: NsDirectionalRectEdge = NsDirectionalRectEdge(15);
}

/// `AppKit.NSDisplayGamut`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSDisplayGamut"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDisplayGamut(pub isize);

impl NsDisplayGamut {
    /// `AppKit.NSDisplayGamut.sRGB`.
    pub const S_RGB: NsDisplayGamut = NsDisplayGamut(1);

    /// `AppKit.NSDisplayGamut.p3`.
    pub const P_3: NsDisplayGamut = NsDisplayGamut(2);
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

impl NsDockTile {
    /// `AppKit.NSDockTile.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSDockTile.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView"))]
    pub fn content_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDockTile.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView", set))]
    pub fn set_content_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDockTile.display()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "display()"))]
    pub fn display(&self) {
        match self.absent {}
    }

    /// `AppKit.NSDockTile.showsApplicationBadge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsApplicationBadge"))]
    pub fn shows_application_badge(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDockTile.showsApplicationBadge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsApplicationBadge", set)
    )]
    pub fn set_shows_application_badge(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDockTile.badgeLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeLabel"))]
    pub fn badge_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDockTile.badgeLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeLabel", set))]
    pub fn set_badge_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDockTile.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDockTile {
        platform.never()
    }
}

/// `any AppKit.NSDockTilePlugIn`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSDockTilePlugIn"))]
pub struct AnyNsDockTilePlugIn {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsDockTilePlugIn {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsDockTilePlugIn {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsDockTilePlugIn) -> bool {
        let _ = other;
        match self.absent {}
    }
}
