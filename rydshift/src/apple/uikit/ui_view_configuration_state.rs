// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIViewConfigurationState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIViewConfigurationState")
)]
pub struct UiViewConfigurationState {
    pub(crate) absent: Absent,
}

impl Clone for UiViewConfigurationState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiViewConfigurationState {
    /// `UIKit.UIViewConfigurationState.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> UiTraitCollection {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewConfigurationState.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection", set))]
    pub fn set_trait_collection(&mut self, value: &UiTraitCollection) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.isDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDisabled"))]
    pub fn is_disabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewConfigurationState.isDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDisabled", set))]
    pub fn set_is_disabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewConfigurationState.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected"))]
    pub fn is_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewConfigurationState.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected", set))]
    pub fn set_is_selected(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.isFocused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFocused"))]
    pub fn is_focused(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewConfigurationState.isFocused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFocused", set))]
    pub fn set_is_focused(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiViewConfigurationState {
    /// `UIKit.UIViewConfigurationState.isPinned`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPinned"))]
    pub fn is_pinned(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewConfigurationState.isPinned`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPinned", set))]
    pub fn set_is_pinned(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.init(traitCollection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(traitCollection:)"))]
    pub fn with_trait_collection(
        platform: Platform,
        trait_collection: &UiTraitCollection,
    ) -> UiViewConfigurationState {
        let _ = trait_collection;
        platform.never()
    }

    /// `UIKit.UIViewConfigurationState.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIViewConfigurationState.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `UIKit.UIView.ContentMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIView.ContentMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiViewContentMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scaleToFill"))]
    ScaleToFill,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scaleAspectFit"))]
    ScaleAspectFit,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scaleAspectFill"))]
    ScaleAspectFill,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "redraw"))]
    Redraw,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topLeft"))]
    TopLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topRight"))]
    TopRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomLeft"))]
    BottomLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomRight"))]
    BottomRight,
}

/// `UIKit.UIViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIViewController", main_actor)
)]
pub struct UiViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiViewController {
    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
