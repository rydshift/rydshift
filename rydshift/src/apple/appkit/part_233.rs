// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutDimension {
    /// `AppKit.NSLayoutDimension.constraint(equalToConstant:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(equalToConstant:)")
    )]
    pub fn constraint_equal_to_constant(&self, c: f64) -> NsLayoutConstraint {
        let _ = c;
        match self.absent {}
    }

    /// `AppKit.NSLayoutDimension.constraint(greaterThanOrEqualToConstant:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(greaterThanOrEqualToConstant:)")
    )]
    pub fn constraint_greater_than_or_equal_to_constant(&self, c: f64) -> NsLayoutConstraint {
        let _ = c;
        match self.absent {}
    }

    /// `AppKit.NSLayoutDimension.constraint(lessThanOrEqualToConstant:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(lessThanOrEqualToConstant:)")
    )]
    pub fn constraint_less_than_or_equal_to_constant(&self, c: f64) -> NsLayoutConstraint {
        let _ = c;
        match self.absent {}
    }

    /// `AppKit.NSLayoutDimension.constraint(equalTo:multiplier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(equalTo:multiplier:)")
    )]
    pub fn constraint_equal_to_multiplier(
        &self,
        anchor: &NsLayoutDimension,
        m: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, m);
        match self.absent {}
    }

    /// `AppKit.NSLayoutDimension.constraint(greaterThanOrEqualTo:multiplier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(greaterThanOrEqualTo:multiplier:)")
    )]
    pub fn constraint_greater_than_or_equal_to_multiplier(
        &self,
        anchor: &NsLayoutDimension,
        m: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, m);
        match self.absent {}
    }

    /// `AppKit.NSLayoutDimension.constraint(lessThanOrEqualTo:multiplier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(lessThanOrEqualTo:multiplier:)")
    )]
    pub fn constraint_less_than_or_equal_to_multiplier(
        &self,
        anchor: &NsLayoutDimension,
        m: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, m);
        match self.absent {}
    }

    /// `AppKit.NSLayoutDimension.constraint(equalTo:multiplier:constant:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(equalTo:multiplier:constant:)")
    )]
    pub fn constraint_equal_to_multiplier_constant(
        &self,
        anchor: &NsLayoutDimension,
        m: f64,
        c: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, m, c);
        match self.absent {}
    }

    /// `AppKit.NSLayoutDimension.constraint(greaterThanOrEqualTo:multiplier:constant:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(greaterThanOrEqualTo:multiplier:constant:)")
    )]
    pub fn constraint_greater_than_or_equal_to_multiplier_constant(
        &self,
        anchor: &NsLayoutDimension,
        m: f64,
        c: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, m, c);
        match self.absent {}
    }

    /// `AppKit.NSLayoutDimension.constraint(lessThanOrEqualTo:multiplier:constant:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(lessThanOrEqualTo:multiplier:constant:)")
    )]
    pub fn constraint_less_than_or_equal_to_multiplier_constant(
        &self,
        anchor: &NsLayoutDimension,
        m: f64,
        c: f64,
    ) -> NsLayoutConstraint {
        let _ = (anchor, m, c);
        match self.absent {}
    }

    /// `AppKit.NSLayoutDimension.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsLayoutDimension> {
        let _ = coder;
        platform.never()
    }
}

impl NsLayoutDimension {
    /// `AppKit.NSLayoutDimension.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsLayoutDimension {
        platform.never()
    }
}

/// `AppKit.NSLayoutGuide`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSLayoutGuide"))]
pub struct NsLayoutGuide {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutGuide {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLayoutGuide {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsLayoutGuide> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLayoutGuide) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsLayoutGuide {
    /// `AppKit.NSLayoutGuide.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.owningView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "owningView"))]
    pub fn owning_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutGuide.owningView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "owningView", set))]
    pub fn set_owning_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> NsUserInterfaceItemIdentifier {
        match self.absent {}
    }

    /// Sets `AppKit.NSLayoutGuide.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: &NsUserInterfaceItemIdentifier) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.leadingAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingAnchor"))]
    pub fn leading_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.trailingAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingAnchor"))]
    pub fn trailing_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.leftAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftAnchor"))]
    pub fn left_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.rightAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightAnchor"))]
    pub fn right_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSLayoutGuide.topAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topAnchor"))]
    pub fn top_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }
}
