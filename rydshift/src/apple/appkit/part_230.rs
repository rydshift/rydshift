// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    rydshift_tool::apple(raw = "AppKit.NSLayoutConstraint.Attribute")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutConstraintAttribute(pub isize);

impl NsLayoutConstraintAttribute {
    /// `AppKit.NSLayoutConstraint.Attribute.left`.
    pub const LEFT: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(1);

    /// `AppKit.NSLayoutConstraint.Attribute.right`.
    pub const RIGHT: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(2);

    /// `AppKit.NSLayoutConstraint.Attribute.top`.
    pub const TOP: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(3);

    /// `AppKit.NSLayoutConstraint.Attribute.bottom`.
    pub const BOTTOM: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(4);

    /// `AppKit.NSLayoutConstraint.Attribute.leading`.
    pub const LEADING: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(5);

    /// `AppKit.NSLayoutConstraint.Attribute.trailing`.
    pub const TRAILING: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(6);

    /// `AppKit.NSLayoutConstraint.Attribute.width`.
    pub const WIDTH: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(7);

    /// `AppKit.NSLayoutConstraint.Attribute.height`.
    pub const HEIGHT: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(8);

    /// `AppKit.NSLayoutConstraint.Attribute.centerX`.
    pub const CENTER_X: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(9);

    /// `AppKit.NSLayoutConstraint.Attribute.centerY`.
    pub const CENTER_Y: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(10);

    /// `AppKit.NSLayoutConstraint.Attribute.lastBaseline`.
    pub const LAST_BASELINE: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(11);

    /// `AppKit.NSLayoutConstraint.Attribute.firstBaseline`.
    pub const FIRST_BASELINE: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(12);

    /// `AppKit.NSLayoutConstraint.Attribute.notAnAttribute`.
    pub const NOT_AN_ATTRIBUTE: NsLayoutConstraintAttribute = NsLayoutConstraintAttribute(0);
}

/// `AppKit.NSLayoutConstraint.FormatOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSLayoutConstraint.FormatOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLayoutConstraintFormatOptions(pub usize);

impl std::ops::BitOr for NsLayoutConstraintFormatOptions {
    type Output = NsLayoutConstraintFormatOptions;

    fn bitor(self, other: NsLayoutConstraintFormatOptions) -> NsLayoutConstraintFormatOptions {
        NsLayoutConstraintFormatOptions(self.0 | other.0)
    }
}
