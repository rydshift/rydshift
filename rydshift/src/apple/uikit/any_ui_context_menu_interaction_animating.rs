// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIContextMenuInteractionAnimating`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIContextMenuInteractionAnimating", main_actor)
)]
pub struct AnyUiContextMenuInteractionAnimating {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiContextMenuInteractionAnimating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiContextMenuInteractionAnimating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiContextMenuInteractionAnimating) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIContextMenuInteraction.appearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIContextMenuInteraction.appearance")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiContextMenuInteractionAppearance(pub isize);

impl UiContextMenuInteractionAppearance {
    /// `UIKit.UIContextMenuInteraction.appearance.unknown`.
    pub const UNKNOWN: UiContextMenuInteractionAppearance = UiContextMenuInteractionAppearance(0);

    /// `UIKit.UIContextMenuInteraction.appearance.rich`.
    pub const RICH: UiContextMenuInteractionAppearance = UiContextMenuInteractionAppearance(1);

    /// `UIKit.UIContextMenuInteraction.appearance.compact`.
    pub const COMPACT: UiContextMenuInteractionAppearance = UiContextMenuInteractionAppearance(2);
}

/// `any UIKit.UIContextMenuInteractionCommitAnimating`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIContextMenuInteractionCommitAnimating", main_actor)
)]
pub struct AnyUiContextMenuInteractionCommitAnimating {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiContextMenuInteractionCommitAnimating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiContextMenuInteractionCommitAnimating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiContextMenuInteractionCommitAnimating) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIContextMenuInteractionCommitStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIContextMenuInteractionCommitStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiContextMenuInteractionCommitStyle(pub isize);

impl UiContextMenuInteractionCommitStyle {
    /// `UIKit.UIContextMenuInteractionCommitStyle.dismiss`.
    pub const DISMISS: UiContextMenuInteractionCommitStyle = UiContextMenuInteractionCommitStyle(0);

    /// `UIKit.UIContextMenuInteractionCommitStyle.pop`.
    pub const POP: UiContextMenuInteractionCommitStyle = UiContextMenuInteractionCommitStyle(1);
}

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
    optional_requirement!("contextMenuInteraction(_:configuration:dismissalPreviewForItemWithIdentifier:)" fn context_menu_interaction_configuration_dismissal_preview_for_item_with_identifier(&self, main: MainThread, interaction: UiContextMenuInteraction, configuration: UiContextMenuConfiguration, identifier: AnyNsCopying) -> Option<UiTargetedPreview>);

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

    optional_requirement!("contextMenuInteraction(_:configuration:highlightPreviewForItemWithIdentifier:)" fn context_menu_interaction_configuration_highlight_preview_for_item_with_identifier(&self, main: MainThread, interaction: UiContextMenuInteraction, configuration: UiContextMenuConfiguration, identifier: AnyNsCopying) -> Option<UiTargetedPreview>);
    optional_requirement!("contextMenuInteraction(_:willDisplayMenuFor:animator:)" fn context_menu_interaction_will_display_menu_for_animator(&self, main: MainThread, interaction: UiContextMenuInteraction, configuration: UiContextMenuConfiguration, animator: Option<AnyUiContextMenuInteractionAnimating>));
    optional_requirement!("contextMenuInteraction(_:willEndFor:animator:)" fn context_menu_interaction_will_end_for_animator(&self, main: MainThread, interaction: UiContextMenuInteraction, configuration: UiContextMenuConfiguration, animator: Option<AnyUiContextMenuInteractionAnimating>));
    optional_requirement!("contextMenuInteraction(_:willPerformPreviewActionForMenuWith:animator:)" fn context_menu_interaction_will_perform_preview_action_for_menu_with_animator(&self, main: MainThread, interaction: UiContextMenuInteraction, configuration: UiContextMenuConfiguration, animator: AnyUiContextMenuInteractionCommitAnimating));
}
