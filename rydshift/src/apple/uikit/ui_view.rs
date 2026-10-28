// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIView`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIView", main_actor))]
pub struct UiView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiView {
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

    /// The value, where `object` is a `UIKit.UIView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiView {
    /// `UIKit.UIView.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides"))]
    pub fn trait_overrides(&self) -> UiTraitOverrides {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides", set))]
    pub fn set_trait_overrides(&self, value: &UiTraitOverrides) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.hoverStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hoverStyle"))]
    pub fn hover_style(&self) -> Option<UiHoverStyle> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.hoverStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hoverStyle", set))]
    pub fn set_hover_style(&self, value: Option<&UiHoverStyle>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiView {
        main.never()
    }

    /// `UIKit.UIView.isUserInteractionEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUserInteractionEnabled"))]
    pub fn is_user_interaction_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.isUserInteractionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isUserInteractionEnabled", set)
    )]
    pub fn set_is_user_interaction_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag"))]
    pub fn tag(&self) -> isize {
        match self.absent {}
    }
}

impl UiView {
    /// Sets `UIKit.UIView.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag", set))]
    pub fn set_tag(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.canBecomeFocused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canBecomeFocused"))]
    pub fn can_become_focused(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIView.isFocused`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFocused"))]
    pub fn is_focused(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIView.focusGroupIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusGroupIdentifier"))]
    pub fn focus_group_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.focusGroupIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusGroupIdentifier", set))]
    pub fn set_focus_group_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.focusGroupPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusGroupPriority"))]
    pub fn focus_group_priority(&self) -> UiFocusGroupPriority {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.focusGroupPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusGroupPriority", set))]
    pub fn set_focus_group_priority(&self, value: &UiFocusGroupPriority) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.focusEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusEffect"))]
    pub fn focus_effect(&self) -> Option<UiFocusEffect> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.focusEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusEffect", set))]
    pub fn set_focus_effect(&self, value: Option<&UiFocusEffect>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.semanticContentAttribute`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "semanticContentAttribute"))]
    pub fn semantic_content_attribute(&self) -> UiSemanticContentAttribute {
        match self.absent {}
    }
}
