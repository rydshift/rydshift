// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// `UIKit.UIView.unregisterForTraitChanges(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unregisterForTraitChanges(_:)")
    )]
    pub fn unregister_for_trait_changes(&self, registration: &AnyUiTraitChangeRegistration) {
        let _ = registration;
        match self.absent {}
    }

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

    /// `UIKit.UIView.addInteraction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addInteraction(_:)"))]
    pub fn add_interaction(&self, interaction: &AnyUiInteraction) {
        let _ = interaction;
        match self.absent {}
    }

    /// `UIKit.UIView.removeInteraction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeInteraction(_:)"))]
    pub fn remove_interaction(&self, interaction: &AnyUiInteraction) {
        let _ = interaction;
        match self.absent {}
    }

    /// `UIKit.UIView.interactions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interactions"))]
    pub fn interactions(&self) -> Vec<AnyUiInteraction> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.interactions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interactions", set))]
    pub fn set_interactions(&self, value: &[&AnyUiInteraction]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiView {
        let _ = frame;
        main.never()
    }
}

impl UiView {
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
}

impl UiView {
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

    /// Sets `UIKit.UIView.semanticContentAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "semanticContentAttribute", set)
    )]
    pub fn set_semantic_content_attribute(&self, value: UiSemanticContentAttribute) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.userInterfaceLayoutDirection(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "userInterfaceLayoutDirection(for:)")
    )]
    pub fn user_interface_layout_direction_for(
        main: MainThread,
        attribute: UiSemanticContentAttribute,
    ) -> UiUserInterfaceLayoutDirection {
        let _ = attribute;
        main.never()
    }

    /// `UIKit.UIView.userInterfaceLayoutDirection(for:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "userInterfaceLayoutDirection(for:relativeTo:)")
    )]
    pub fn user_interface_layout_direction_for_relative_to(
        main: MainThread,
        semantic_content_attribute: UiSemanticContentAttribute,
        layout_direction: UiUserInterfaceLayoutDirection,
    ) -> UiUserInterfaceLayoutDirection {
        let _ = (semantic_content_attribute, layout_direction);
        main.never()
    }

    /// `UIKit.UIView.effectiveUserInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "effectiveUserInterfaceLayoutDirection")
    )]
    pub fn effective_user_interface_layout_direction(&self) -> UiUserInterfaceLayoutDirection {
        match self.absent {}
    }

    /// `UIKit.UIView.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }
}
