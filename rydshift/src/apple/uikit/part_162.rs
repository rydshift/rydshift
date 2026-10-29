// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiControl {
    /// Sets `UIKit.UIControl.contentVerticalAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentVerticalAlignment", set)
    )]
    pub fn set_content_vertical_alignment(&self, value: UiControlContentVerticalAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIControl.contentHorizontalAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentHorizontalAlignment")
    )]
    pub fn content_horizontal_alignment(&self) -> UiControlContentHorizontalAlignment {
        match self.absent {}
    }

    /// Sets `UIKit.UIControl.contentHorizontalAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentHorizontalAlignment", set)
    )]
    pub fn set_content_horizontal_alignment(&self, value: UiControlContentHorizontalAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIControl.effectiveContentHorizontalAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "effectiveContentHorizontalAlignment")
    )]
    pub fn effective_content_horizontal_alignment(&self) -> UiControlContentHorizontalAlignment {
        match self.absent {}
    }

    /// `UIKit.UIControl.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> UiControlState {
        match self.absent {}
    }

    /// `UIKit.UIControl.isTracking`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTracking"))]
    pub fn is_tracking(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIControl.isTouchInside`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTouchInside"))]
    pub fn is_touch_inside(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIControl.beginTracking(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginTracking(_:with:)"))]
    pub fn begin_tracking(&self, touch: &UiTouch, event: Option<&UiEvent>) -> bool {
        let _ = (touch, event);
        match self.absent {}
    }

    /// `UIKit.UIControl.continueTracking(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "continueTracking(_:with:)"))]
    pub fn continue_tracking(&self, touch: &UiTouch, event: Option<&UiEvent>) -> bool {
        let _ = (touch, event);
        match self.absent {}
    }

    /// `UIKit.UIControl.endTracking(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endTracking(_:with:)"))]
    pub fn end_tracking(&self, touch: Option<&UiTouch>, event: Option<&UiEvent>) {
        let _ = (touch, event);
        match self.absent {}
    }
}

impl UiControl {
    /// `UIKit.UIControl.cancelTracking(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancelTracking(with:)"))]
    pub fn cancel_tracking(&self, event: Option<&UiEvent>) {
        let _ = event;
        match self.absent {}
    }

    /// `UIKit.UIControl.addAction(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addAction(_:for:)"))]
    pub fn add_action(&self, action: &UiAction, control_events: UiControlEvent) {
        let _ = (action, control_events);
        match self.absent {}
    }

    /// `UIKit.UIControl.removeAction(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeAction(_:for:)"))]
    pub fn remove_action_for(&self, action: &UiAction, control_events: UiControlEvent) {
        let _ = (action, control_events);
        match self.absent {}
    }

    /// `UIKit.UIControl.removeAction(identifiedBy:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeAction(identifiedBy:for:)")
    )]
    pub fn remove_action_identified_by_for(
        &self,
        action_identifier: &UiActionIdentifier,
        control_events: UiControlEvent,
    ) {
        let _ = (action_identifier, control_events);
        match self.absent {}
    }

    /// `UIKit.UIControl.performPrimaryAction()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performPrimaryAction()"))]
    pub fn perform_primary_action(&self) {
        match self.absent {}
    }

    /// `UIKit.UIControl.allControlEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allControlEvents"))]
    pub fn all_control_events(&self) -> UiControlEvent {
        match self.absent {}
    }

    /// `UIKit.UIControl.actions(forTarget:forControlEvent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "actions(forTarget:forControlEvent:)")
    )]
    pub fn actions(
        &self,
        target: Option<&NsObject>,
        control_event: UiControlEvent,
    ) -> Option<Vec<String>> {
        let _ = (target, control_event);
        match self.absent {}
    }

    /// `UIKit.UIControl.sendAction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendAction(_:)"))]
    pub fn send_action(&self, action: &UiAction) {
        let _ = action;
        match self.absent {}
    }

    /// `UIKit.UIControl.sendActions(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendActions(for:)"))]
    pub fn send_actions(&self, control_events: UiControlEvent) {
        let _ = control_events;
        match self.absent {}
    }

    /// `UIKit.UIControl.contextMenuInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contextMenuInteraction"))]
    pub fn context_menu_interaction(&self) -> Option<UiContextMenuInteraction> {
        match self.absent {}
    }
}

impl UiControl {
    /// `UIKit.UIControl.isContextMenuInteractionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isContextMenuInteractionEnabled")
    )]
    pub fn is_context_menu_interaction_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIControl.isContextMenuInteractionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isContextMenuInteractionEnabled", set)
    )]
    pub fn set_is_context_menu_interaction_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIControl.showsMenuAsPrimaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsMenuAsPrimaryAction"))]
    pub fn shows_menu_as_primary_action(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIControl.showsMenuAsPrimaryAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsMenuAsPrimaryAction", set)
    )]
    pub fn set_shows_menu_as_primary_action(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIControl.menuAttachmentPoint(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "menuAttachmentPoint(for:)"))]
    pub fn menu_attachment_point(&self, configuration: &UiContextMenuConfiguration) -> CgPoint {
        let _ = configuration;
        match self.absent {}
    }

    /// `UIKit.UIControl.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip"))]
    pub fn tool_tip(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIControl.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip", set))]
    pub fn set_tool_tip(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIControl.toolTipInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTipInteraction"))]
    pub fn tool_tip_interaction(&self) -> Option<UiToolTipInteraction> {
        match self.absent {}
    }

    /// `UIKit.UIControl.isSymbolAnimationEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSymbolAnimationEnabled"))]
    pub fn is_symbol_animation_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIControl.isSymbolAnimationEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isSymbolAnimationEnabled", set)
    )]
    pub fn set_is_symbol_animation_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
