// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISelectionFeedbackGenerator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISelectionFeedbackGenerator", main_actor)
)]
pub struct UiSelectionFeedbackGenerator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSelectionFeedbackGenerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSelectionFeedbackGenerator {
    /// The value as a `UIKit.UIFeedbackGenerator`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_feedback_generator(&self) -> UiFeedbackGenerator {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISelectionFeedbackGenerator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSelectionFeedbackGenerator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSelectionFeedbackGenerator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSelectionFeedbackGenerator {
    /// `UIKit.UISelectionFeedbackGenerator.selectionChanged()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectionChanged()"))]
    pub fn selection_changed(&self) {
        match self.absent {}
    }

    /// `UIKit.UISelectionFeedbackGenerator.selectionChanged(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectionChanged(at:)"))]
    pub fn selection_changed_at(&self, location: CgPoint) {
        let _ = location;
        match self.absent {}
    }

    /// `UIKit.UISelectionFeedbackGenerator.init(view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:)"))]
    pub fn with_view(main: MainThread, view: &UiView) -> UiSelectionFeedbackGenerator {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UISemanticContentAttribute`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UISemanticContentAttribute")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiSemanticContentAttribute(pub isize);

impl UiSemanticContentAttribute {
    /// `UIKit.UISemanticContentAttribute.unspecified`.
    pub const UNSPECIFIED: UiSemanticContentAttribute = UiSemanticContentAttribute(0);

    /// `UIKit.UISemanticContentAttribute.playback`.
    pub const PLAYBACK: UiSemanticContentAttribute = UiSemanticContentAttribute(1);

    /// `UIKit.UISemanticContentAttribute.spatial`.
    pub const SPATIAL: UiSemanticContentAttribute = UiSemanticContentAttribute(2);

    /// `UIKit.UISemanticContentAttribute.forceLeftToRight`.
    pub const FORCE_LEFT_TO_RIGHT: UiSemanticContentAttribute = UiSemanticContentAttribute(3);

    /// `UIKit.UISemanticContentAttribute.forceRightToLeft`.
    pub const FORCE_RIGHT_TO_LEFT: UiSemanticContentAttribute = UiSemanticContentAttribute(4);
}

/// `UIKit.UIShadowProperties`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIShadowProperties"))]
pub struct UiShadowProperties {
    pub(crate) absent: Absent,
}

impl Clone for UiShadowProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiShadowProperties {
    /// `UIKit.UIShadowProperties.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> UiColor {
        match self.absent {}
    }

    /// Sets `UIKit.UIShadowProperties.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&mut self, value: &UiColor) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIShadowProperties.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opacity"))]
    pub fn opacity(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIShadowProperties.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opacity", set))]
    pub fn set_opacity(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIShadowProperties.radius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "radius"))]
    pub fn radius(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIShadowProperties.radius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "radius", set))]
    pub fn set_radius(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIShadowProperties.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offset"))]
    pub fn offset(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `UIKit.UIShadowProperties.offset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "offset", set))]
    pub fn set_offset(&mut self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIShadowProperties.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path"))]
    pub fn path(&self) -> Option<UiBezierPath> {
        match self.absent {}
    }

    /// Sets `UIKit.UIShadowProperties.path`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "path", set))]
    pub fn set_path(&mut self, value: Option<&UiBezierPath>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiShadowProperties {
    /// `UIKit.UIShadowProperties.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIShadowProperties.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIShadowProperties.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `UIKit.UIShape`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIShape"))]
pub struct UiShape {
    pub(crate) absent: Absent,
}

impl Clone for UiShape {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
