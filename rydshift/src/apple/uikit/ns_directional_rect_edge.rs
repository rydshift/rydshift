// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSDirectionalRectEdge`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.NSDirectionalRectEdge")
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
    /// `UIKit.NSDirectionalRectEdge.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top"))]
    pub fn top(platform: Platform) -> NsDirectionalRectEdge {
        platform.never()
    }

    /// `UIKit.NSDirectionalRectEdge.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> NsDirectionalRectEdge {
        platform.never()
    }

    /// `UIKit.NSDirectionalRectEdge.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom"))]
    pub fn bottom(platform: Platform) -> NsDirectionalRectEdge {
        platform.never()
    }

    /// `UIKit.NSDirectionalRectEdge.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> NsDirectionalRectEdge {
        platform.never()
    }

    /// `UIKit.NSDirectionalRectEdge.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> NsDirectionalRectEdge {
        platform.never()
    }
}

/// `Foundation.NSItemProvider.PreferredPresentationStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.NSItemProvider.PreferredPresentationStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsItemProviderPreferredPresentationStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inline"))]
    Inline,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "attachment"))]
    Attachment,
}

/// `UIKit.NSLayoutConstraint`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSLayoutConstraint", main_actor)
)]
pub struct NsLayoutConstraint {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsLayoutConstraint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsLayoutConstraint {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSLayoutConstraint`.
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
    /// `UIKit.NSLayoutConstraint.priority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "priority"))]
    pub fn priority(&self) -> UiLayoutPriority {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutConstraint.priority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "priority", set))]
    pub fn set_priority(&self, value: &UiLayoutPriority) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutConstraint.shouldBeArchived`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldBeArchived"))]
    pub fn should_be_archived(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutConstraint.shouldBeArchived`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldBeArchived", set))]
    pub fn set_should_be_archived(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutConstraint.firstAttribute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstAttribute"))]
    pub fn first_attribute(&self) -> NsLayoutConstraintAttribute {
        match self.absent {}
    }

    /// `UIKit.NSLayoutConstraint.secondAttribute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondAttribute"))]
    pub fn second_attribute(&self) -> NsLayoutConstraintAttribute {
        match self.absent {}
    }

    /// `UIKit.NSLayoutConstraint.relation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "relation"))]
    pub fn relation(&self) -> NsLayoutConstraintRelation {
        match self.absent {}
    }

    /// `UIKit.NSLayoutConstraint.multiplier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "multiplier"))]
    pub fn multiplier(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.NSLayoutConstraint.constant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "constant"))]
    pub fn constant(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutConstraint.constant`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "constant", set))]
    pub fn set_constant(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsLayoutConstraint {
    /// `UIKit.NSLayoutConstraint.isActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActive"))]
    pub fn is_active(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutConstraint.isActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActive", set))]
    pub fn set_is_active(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutConstraint.activate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "activate(_:)"))]
    pub fn activate(main: MainThread, constraints: &[&NsLayoutConstraint]) {
        let _ = constraints;
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.deactivate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "deactivate(_:)"))]
    pub fn deactivate(main: MainThread, constraints: &[&NsLayoutConstraint]) {
        let _ = constraints;
        main.never()
    }

    /// `UIKit.NSLayoutConstraint.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.NSLayoutConstraint.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.NSLayoutConstraint.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsLayoutConstraint {
        main.never()
    }
}
