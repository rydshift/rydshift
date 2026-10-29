// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLayoutDimension {
    /// `UIKit.NSLayoutDimension.constraint(equalToConstant:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(equalToConstant:)")
    )]
    pub fn constraint_equal_to_constant(&self, c: f64) -> NsLayoutConstraint {
        let _ = c;
        match self.absent {}
    }

    /// `UIKit.NSLayoutDimension.constraint(greaterThanOrEqualToConstant:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(greaterThanOrEqualToConstant:)")
    )]
    pub fn constraint_greater_than_or_equal_to_constant(&self, c: f64) -> NsLayoutConstraint {
        let _ = c;
        match self.absent {}
    }

    /// `UIKit.NSLayoutDimension.constraint(lessThanOrEqualToConstant:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "constraint(lessThanOrEqualToConstant:)")
    )]
    pub fn constraint_less_than_or_equal_to_constant(&self, c: f64) -> NsLayoutConstraint {
        let _ = c;
        match self.absent {}
    }

    /// `UIKit.NSLayoutDimension.constraint(equalTo:multiplier:)`.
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

    /// `UIKit.NSLayoutDimension.constraint(greaterThanOrEqualTo:multiplier:)`.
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

    /// `UIKit.NSLayoutDimension.constraint(lessThanOrEqualTo:multiplier:)`.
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

    /// `UIKit.NSLayoutDimension.constraint(equalTo:multiplier:constant:)`.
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

    /// `UIKit.NSLayoutDimension.constraint(greaterThanOrEqualTo:multiplier:constant:)`.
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

    /// `UIKit.NSLayoutDimension.constraint(lessThanOrEqualTo:multiplier:constant:)`.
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

    /// `UIKit.NSLayoutDimension.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsLayoutDimension> {
        let _ = coder;
        main.never()
    }
}

impl NsLayoutDimension {
    /// `UIKit.NSLayoutDimension.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsLayoutDimension {
        main.never()
    }
}

/// `UIKit.NSLayoutManager`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSLayoutManager"))]
pub struct NsLayoutManager {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutManager {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLayoutManager {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSLayoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsLayoutManager> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLayoutManager) -> bool {
        let _ = other;
        match self.absent {}
    }
}
