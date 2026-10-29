// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIDragInteractionDelegate`, which a type conforms to through an adapter: `AnyUiDragInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIDragInteractionDelegate")
)]
pub trait UiDragInteractionDelegate: Sized + 'static {
    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:item:willAnimateCancelWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:item:willAnimateCancelWith:)")
    )]
    fn drag_interaction_item_will_animate_cancel_with(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        item: UiDragItem,
        animator: AnyUiDragAnimating,
    ) {
        let _ = (interaction, item, animator);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:itemsForAddingTo:withTouchAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:itemsForAddingTo:withTouchAt:)")
    )]
    fn drag_interaction_items_for_adding_to_with_touch_at(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        session: AnyUiDragSession,
        point: CgPoint,
    ) -> Vec<UiDragItem> {
        let _ = (interaction, session, point);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:itemsForBeginning:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:itemsForBeginning:)")
    )]
    fn drag_interaction_items_for_beginning(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        session: AnyUiDragSession,
    ) -> Vec<UiDragItem>;

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:prefersFullSizePreviewsFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:prefersFullSizePreviewsFor:)")
    )]
    fn drag_interaction_prefers_full_size_previews_for(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        session: AnyUiDragSession,
    ) -> bool {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:previewForCancelling:withDefault:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:previewForCancelling:withDefault:)")
    )]
    fn drag_interaction_preview_for_cancelling_with_default(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        item: UiDragItem,
        default_preview: UiTargetedDragPreview,
    ) -> Option<UiTargetedDragPreview> {
        let _ = (interaction, item, default_preview);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:previewForLifting:session:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:previewForLifting:session:)")
    )]
    fn drag_interaction_preview_for_lifting_session(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        item: UiDragItem,
        session: AnyUiDragSession,
    ) -> Option<UiTargetedDragPreview> {
        let _ = (interaction, item, session);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:sessionAllowsMoveOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:sessionAllowsMoveOperation:)")
    )]
    fn drag_interaction_session_allows_move_operation(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        session: AnyUiDragSession,
    ) -> bool {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:session:didEndWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:session:didEndWith:)")
    )]
    fn drag_interaction_session_did_end_with(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        session: AnyUiDragSession,
        operation: UiDropOperation,
    ) {
        let _ = (interaction, session, operation);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:sessionDidMove:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:sessionDidMove:)")
    )]
    fn drag_interaction_session_did_move(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        session: AnyUiDragSession,
    ) {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:sessionDidTransferItems:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:sessionDidTransferItems:)")
    )]
    fn drag_interaction_session_did_transfer_items(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        session: AnyUiDragSession,
    ) {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:sessionForAddingItems:withTouchAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "dragInteraction(_:sessionForAddingItems:withTouchAt:)"
        )
    )]
    fn drag_interaction_session_for_adding_items_with_touch_at(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        sessions: Vec<AnyUiDragSession>,
        point: CgPoint,
    ) -> Option<AnyUiDragSession> {
        let _ = (interaction, sessions, point);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:sessionIsRestrictedToDraggingApplication:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "dragInteraction(_:sessionIsRestrictedToDraggingApplication:)"
        )
    )]
    fn drag_interaction_session_is_restricted_to_dragging_application(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        session: AnyUiDragSession,
    ) -> bool {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:session:willAdd:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:session:willAdd:for:)")
    )]
    fn drag_interaction_session_will_add_for(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        session: AnyUiDragSession,
        items: Vec<UiDragItem>,
        adding_interaction: UiDragInteraction,
    ) {
        let _ = (interaction, session, items, adding_interaction);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:sessionWillBegin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:sessionWillBegin:)")
    )]
    fn drag_interaction_session_will_begin(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        session: AnyUiDragSession,
    ) {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:session:willEndWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:session:willEndWith:)")
    )]
    fn drag_interaction_session_will_end_with(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        session: AnyUiDragSession,
        operation: UiDropOperation,
    ) {
        let _ = (interaction, session, operation);
        main.never()
    }

    /// `UIKit.UIDragInteractionDelegate.dragInteraction(_:willAnimateLiftWith:session:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dragInteraction(_:willAnimateLiftWith:session:)")
    )]
    fn drag_interaction_will_animate_lift_with_session(
        &self,
        main: MainThread,
        interaction: UiDragInteraction,
        animator: AnyUiDragAnimating,
        session: AnyUiDragSession,
    ) {
        let _ = (interaction, animator, session);
        main.never()
    }
}
