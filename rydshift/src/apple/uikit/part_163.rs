// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiControl {
    /// `UIKit.UIControl.contextMenuInteraction(_:configurationForMenuAtLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contextMenuInteraction(_:configurationForMenuAtLocation:)")
    )]
    pub fn context_menu_interaction_configuration_for_menu_at_location(
        &self,
        interaction: &UiContextMenuInteraction,
        location: CgPoint,
    ) -> Option<UiContextMenuConfiguration> {
        let _ = (interaction, location);
        match self.absent {}
    }

    /// `UIKit.UIControl.contextMenuInteraction(_:previewForHighlightingMenuWithConfiguration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "contextMenuInteraction(_:previewForHighlightingMenuWithConfiguration:)"
        )
    )]
    pub fn context_menu_interaction_preview_for_highlighting_menu_with_configuration(
        &self,
        interaction: &UiContextMenuInteraction,
        configuration: &UiContextMenuConfiguration,
    ) -> Option<UiTargetedPreview> {
        let _ = (interaction, configuration);
        match self.absent {}
    }

    /// `UIKit.UIControl.contextMenuInteraction(_:previewForDismissingMenuWithConfiguration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "contextMenuInteraction(_:previewForDismissingMenuWithConfiguration:)"
        )
    )]
    pub fn context_menu_interaction_preview_for_dismissing_menu_with_configuration(
        &self,
        interaction: &UiContextMenuInteraction,
        configuration: &UiContextMenuConfiguration,
    ) -> Option<UiTargetedPreview> {
        let _ = (interaction, configuration);
        match self.absent {}
    }

    /// `UIKit.UIControl.contextMenuInteraction(_:willDisplayMenuFor:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contextMenuInteraction(_:willDisplayMenuFor:animator:)")
    )]
    pub fn context_menu_interaction_will_display_menu_for_animator(
        &self,
        interaction: &UiContextMenuInteraction,
        configuration: &UiContextMenuConfiguration,
        animator: Option<&AnyUiContextMenuInteractionAnimating>,
    ) {
        let _ = (interaction, configuration, animator);
        match self.absent {}
    }

    /// `UIKit.UIControl.contextMenuInteraction(_:willEndFor:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "contextMenuInteraction(_:willEndFor:animator:)")
    )]
    pub fn context_menu_interaction_will_end_for_animator(
        &self,
        interaction: &UiContextMenuInteraction,
        configuration: &UiContextMenuConfiguration,
        animator: Option<&AnyUiContextMenuInteractionAnimating>,
    ) {
        let _ = (interaction, configuration, animator);
        match self.absent {}
    }

    /// `UIKit.UIControl.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiControl {
        main.never()
    }

    /// `UIKit.UIControl.contextMenuInteraction(_:configuration:highlightPreviewForItemWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "contextMenuInteraction(_:configuration:highlightPreviewForItemWithIdentifier:)"
        )
    )]
    pub fn context_menu_interaction_configuration_highlight_preview_for_item_with_identifier(
        &self,
        interaction: &UiContextMenuInteraction,
        configuration: &UiContextMenuConfiguration,
        identifier: &AnyNsCopying,
    ) -> Option<UiTargetedPreview> {
        let _ = (interaction, configuration, identifier);
        match self.absent {}
    }

    /// `UIKit.UIControl.contextMenuInteraction(_:configuration:dismissalPreviewForItemWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "contextMenuInteraction(_:configuration:dismissalPreviewForItemWithIdentifier:)"
        )
    )]
    pub fn context_menu_interaction_configuration_dismissal_preview_for_item_with_identifier(
        &self,
        interaction: &UiContextMenuInteraction,
        configuration: &UiContextMenuConfiguration,
        identifier: &AnyNsCopying,
    ) -> Option<UiTargetedPreview> {
        let _ = (interaction, configuration, identifier);
        match self.absent {}
    }

    /// `UIKit.UIControl.contextMenuInteraction(_:willPerformPreviewActionForMenuWith:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "contextMenuInteraction(_:willPerformPreviewActionForMenuWith:animator:)"
        )
    )]
    pub fn context_menu_interaction_will_perform_preview_action_for_menu_with_animator(
        &self,
        interaction: &UiContextMenuInteraction,
        configuration: &UiContextMenuConfiguration,
        animator: &AnyUiContextMenuInteractionCommitAnimating,
    ) {
        let _ = (interaction, configuration, animator);
        match self.absent {}
    }
}

/// `UIKit.UIControl.ContentHorizontalAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIControl.ContentHorizontalAlignment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiControlContentHorizontalAlignment(pub isize);

impl UiControlContentHorizontalAlignment {
    /// `UIKit.UIControl.ContentHorizontalAlignment.center`.
    pub const CENTER: UiControlContentHorizontalAlignment = UiControlContentHorizontalAlignment(0);

    /// `UIKit.UIControl.ContentHorizontalAlignment.left`.
    pub const LEFT: UiControlContentHorizontalAlignment = UiControlContentHorizontalAlignment(1);

    /// `UIKit.UIControl.ContentHorizontalAlignment.right`.
    pub const RIGHT: UiControlContentHorizontalAlignment = UiControlContentHorizontalAlignment(2);

    /// `UIKit.UIControl.ContentHorizontalAlignment.fill`.
    pub const FILL: UiControlContentHorizontalAlignment = UiControlContentHorizontalAlignment(3);

    /// `UIKit.UIControl.ContentHorizontalAlignment.leading`.
    pub const LEADING: UiControlContentHorizontalAlignment = UiControlContentHorizontalAlignment(4);

    /// `UIKit.UIControl.ContentHorizontalAlignment.trailing`.
    pub const TRAILING: UiControlContentHorizontalAlignment =
        UiControlContentHorizontalAlignment(5);
}

/// `UIKit.UIControl.ContentVerticalAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIControl.ContentVerticalAlignment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiControlContentVerticalAlignment(pub isize);

impl UiControlContentVerticalAlignment {
    /// `UIKit.UIControl.ContentVerticalAlignment.center`.
    pub const CENTER: UiControlContentVerticalAlignment = UiControlContentVerticalAlignment(0);

    /// `UIKit.UIControl.ContentVerticalAlignment.top`.
    pub const TOP: UiControlContentVerticalAlignment = UiControlContentVerticalAlignment(1);

    /// `UIKit.UIControl.ContentVerticalAlignment.bottom`.
    pub const BOTTOM: UiControlContentVerticalAlignment = UiControlContentVerticalAlignment(2);

    /// `UIKit.UIControl.ContentVerticalAlignment.fill`.
    pub const FILL: UiControlContentVerticalAlignment = UiControlContentVerticalAlignment(3);
}

/// `UIKit.UIControl.Event`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIControl.Event", options))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiControlEvent(pub usize);

impl std::ops::BitOr for UiControlEvent {
    type Output = UiControlEvent;

    fn bitor(self, other: UiControlEvent) -> UiControlEvent {
        UiControlEvent(self.0 | other.0)
    }
}
