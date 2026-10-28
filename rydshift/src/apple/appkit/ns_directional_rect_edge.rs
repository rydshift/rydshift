// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `AppKit.NSDocument`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDocument", main_actor)
)]
pub struct NsDocument {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsDocument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsDocument {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDocument> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDocument) -> bool {
        let _ = other;
        match self.absent {}
    }
}
