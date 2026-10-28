// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSImageView.FrameStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSImageView.FrameStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsImageViewFrameStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "photo"))]
    Photo,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "grayBezel"))]
    GrayBezel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "groove"))]
    Groove,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "button"))]
    Button,
}

/// `AppKit.NSLayoutConstraint`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSLayoutConstraint"))]
pub struct NsLayoutConstraint {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutConstraint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLayoutConstraint {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSLayoutConstraint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsLayoutConstraint> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLayoutConstraint) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsLayoutConstraint {
    /// `AppKit.NSLayoutConstraint.priority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "priority"))]
    pub fn priority(&self) -> NsLayoutConstraintPriority {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutConstraint.priority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "priority", set))]
    pub fn set_priority(&self, value: &NsLayoutConstraintPriority) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutConstraint.shouldBeArchived`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldBeArchived"))]
    pub fn should_be_archived(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutConstraint.shouldBeArchived`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldBeArchived", set))]
    pub fn set_should_be_archived(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutConstraint.firstAttribute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstAttribute"))]
    pub fn first_attribute(&self) -> NsLayoutConstraintAttribute {
        match self.absent {}
    }

    /// `AppKit.NSLayoutConstraint.secondAttribute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondAttribute"))]
    pub fn second_attribute(&self) -> NsLayoutConstraintAttribute {
        match self.absent {}
    }

    /// `AppKit.NSLayoutConstraint.relation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "relation"))]
    pub fn relation(&self) -> NsLayoutConstraintRelation {
        match self.absent {}
    }

    /// `AppKit.NSLayoutConstraint.multiplier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "multiplier"))]
    pub fn multiplier(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSLayoutConstraint.constant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "constant"))]
    pub fn constant(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutConstraint.constant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "constant", set))]
    pub fn set_constant(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsLayoutConstraint {
    /// `AppKit.NSLayoutConstraint.isActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActive"))]
    pub fn is_active(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutConstraint.isActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActive", set))]
    pub fn set_is_active(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutConstraint.activate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "activate(_:)"))]
    pub fn activate(platform: Platform, constraints: &[&NsLayoutConstraint]) {
        let _ = constraints;
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.deactivate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "deactivate(_:)"))]
    pub fn deactivate(platform: Platform, constraints: &[&NsLayoutConstraint]) {
        let _ = constraints;
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutConstraint.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutConstraint.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsLayoutConstraint {
        platform.never()
    }

    /// `AppKit.NSLayoutConstraint.animator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animator()"))]
    pub fn animator(&self) -> NsLayoutConstraint {
        match self.absent {}
    }
}

/// `AppKit.NSLayoutConstraint.Attribute`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSLayoutConstraint.Attribute")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsLayoutConstraintAttribute {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "width"))]
    Width,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "height"))]
    Height,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "centerX"))]
    CenterX,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "centerY"))]
    CenterY,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lastBaseline"))]
    LastBaseline,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "firstBaseline"))]
    FirstBaseline,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "notAnAttribute"))]
    NotAnAttribute,
}
