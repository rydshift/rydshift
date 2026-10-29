// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIContextMenuInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIContextMenuInteractionDelegate", main_actor)
)]
pub struct AnyUiContextMenuInteractionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiContextMenuInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiContextMenuInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiContextMenuInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiContextMenuInteractionDelegate {
    /// An object that conforms to `UIKit.UIContextMenuInteractionDelegate` by `value`'s impl of `UiContextMenuInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiContextMenuInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiContextMenuInteractionDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIContextMenuInteractionDelegate`, which a type conforms to through an adapter: `AnyUiContextMenuInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIContextMenuInteractionDelegate")
)]
pub trait UiContextMenuInteractionDelegate: Sized + 'static {
    /// `UIKit.UIContextMenuInteractionDelegate.contextMenuInteraction(_:configuration:dismissalPreviewForItemWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "contextMenuInteraction(_:configuration:dismissalPreviewForItemWithIdentifier:)"
        )
    )]
    fn context_menu_interaction_configuration_dismissal_preview_for_item_with_identifier(
        &self,
        main: MainThread,
        interaction: UiContextMenuInteraction,
        configuration: UiContextMenuConfiguration,
        identifier: AnyNsCopying,
    ) -> Option<UiTargetedPreview> {
        let _ = (interaction, configuration, identifier);
        main.never()
    }

    /// `UIKit.UIContextMenuInteractionDelegate.contextMenuInteraction(_:configurationForMenuAtLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "contextMenuInteraction(_:configurationForMenuAtLocation:)"
        )
    )]
    fn context_menu_interaction_configuration_for_menu_at_location(
        &self,
        main: MainThread,
        interaction: UiContextMenuInteraction,
        location: CgPoint,
    ) -> Option<UiContextMenuConfiguration>;

    /// `UIKit.UIContextMenuInteractionDelegate.contextMenuInteraction(_:configuration:highlightPreviewForItemWithIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "contextMenuInteraction(_:configuration:highlightPreviewForItemWithIdentifier:)"
        )
    )]
    fn context_menu_interaction_configuration_highlight_preview_for_item_with_identifier(
        &self,
        main: MainThread,
        interaction: UiContextMenuInteraction,
        configuration: UiContextMenuConfiguration,
        identifier: AnyNsCopying,
    ) -> Option<UiTargetedPreview> {
        let _ = (interaction, configuration, identifier);
        main.never()
    }

    /// `UIKit.UIContextMenuInteractionDelegate.contextMenuInteraction(_:willDisplayMenuFor:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "contextMenuInteraction(_:willDisplayMenuFor:animator:)"
        )
    )]
    fn context_menu_interaction_will_display_menu_for_animator(
        &self,
        main: MainThread,
        interaction: UiContextMenuInteraction,
        configuration: UiContextMenuConfiguration,
        animator: Option<AnyUiContextMenuInteractionAnimating>,
    ) {
        let _ = (interaction, configuration, animator);
        main.never()
    }

    /// `UIKit.UIContextMenuInteractionDelegate.contextMenuInteraction(_:willEndFor:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "contextMenuInteraction(_:willEndFor:animator:)")
    )]
    fn context_menu_interaction_will_end_for_animator(
        &self,
        main: MainThread,
        interaction: UiContextMenuInteraction,
        configuration: UiContextMenuConfiguration,
        animator: Option<AnyUiContextMenuInteractionAnimating>,
    ) {
        let _ = (interaction, configuration, animator);
        main.never()
    }

    /// `UIKit.UIContextMenuInteractionDelegate.contextMenuInteraction(_:willPerformPreviewActionForMenuWith:animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "contextMenuInteraction(_:willPerformPreviewActionForMenuWith:animator:)"
        )
    )]
    fn context_menu_interaction_will_perform_preview_action_for_menu_with_animator(
        &self,
        main: MainThread,
        interaction: UiContextMenuInteraction,
        configuration: UiContextMenuConfiguration,
        animator: AnyUiContextMenuInteractionCommitAnimating,
    ) {
        let _ = (interaction, configuration, animator);
        main.never()
    }
}

/// `UIKit.UIContextualAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIContextualAction", main_actor)
)]
pub struct UiContextualAction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiContextualAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiContextualAction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIContextualAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiContextualAction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiContextualAction) -> bool {
        let _ = other;
        match self.absent {}
    }
}
