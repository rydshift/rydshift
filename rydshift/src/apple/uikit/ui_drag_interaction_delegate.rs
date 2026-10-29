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
    optional_requirement!("dragInteraction(_:item:willAnimateCancelWith:)" fn drag_interaction_item_will_animate_cancel_with(&self, main: MainThread, interaction: UiDragInteraction, item: UiDragItem, animator: AnyUiDragAnimating));
    optional_requirement!("dragInteraction(_:itemsForAddingTo:withTouchAt:)" fn drag_interaction_items_for_adding_to_with_touch_at(&self, main: MainThread, interaction: UiDragInteraction, session: AnyUiDragSession, point: CgPoint) -> Vec<UiDragItem>);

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

    optional_requirement!("dragInteraction(_:prefersFullSizePreviewsFor:)" fn drag_interaction_prefers_full_size_previews_for(&self, main: MainThread, interaction: UiDragInteraction, session: AnyUiDragSession) -> bool);
    optional_requirement!("dragInteraction(_:previewForCancelling:withDefault:)" fn drag_interaction_preview_for_cancelling_with_default(&self, main: MainThread, interaction: UiDragInteraction, item: UiDragItem, default_preview: UiTargetedDragPreview) -> Option<UiTargetedDragPreview>);
    optional_requirement!("dragInteraction(_:previewForLifting:session:)" fn drag_interaction_preview_for_lifting_session(&self, main: MainThread, interaction: UiDragInteraction, item: UiDragItem, session: AnyUiDragSession) -> Option<UiTargetedDragPreview>);
    optional_requirement!("dragInteraction(_:sessionAllowsMoveOperation:)" fn drag_interaction_session_allows_move_operation(&self, main: MainThread, interaction: UiDragInteraction, session: AnyUiDragSession) -> bool);
    optional_requirement!("dragInteraction(_:session:didEndWith:)" fn drag_interaction_session_did_end_with(&self, main: MainThread, interaction: UiDragInteraction, session: AnyUiDragSession, operation: UiDropOperation));
    optional_requirement!("dragInteraction(_:sessionDidMove:)" fn drag_interaction_session_did_move(&self, main: MainThread, interaction: UiDragInteraction, session: AnyUiDragSession));
    optional_requirement!("dragInteraction(_:sessionDidTransferItems:)" fn drag_interaction_session_did_transfer_items(&self, main: MainThread, interaction: UiDragInteraction, session: AnyUiDragSession));
    optional_requirement!("dragInteraction(_:sessionForAddingItems:withTouchAt:)" fn drag_interaction_session_for_adding_items_with_touch_at(&self, main: MainThread, interaction: UiDragInteraction, sessions: Vec<AnyUiDragSession>, point: CgPoint) -> Option<AnyUiDragSession>);
    optional_requirement!("dragInteraction(_:sessionIsRestrictedToDraggingApplication:)" fn drag_interaction_session_is_restricted_to_dragging_application(&self, main: MainThread, interaction: UiDragInteraction, session: AnyUiDragSession) -> bool);
    optional_requirement!("dragInteraction(_:session:willAdd:for:)" fn drag_interaction_session_will_add_for(&self, main: MainThread, interaction: UiDragInteraction, session: AnyUiDragSession, items: Vec<UiDragItem>, adding_interaction: UiDragInteraction));
    optional_requirement!("dragInteraction(_:sessionWillBegin:)" fn drag_interaction_session_will_begin(&self, main: MainThread, interaction: UiDragInteraction, session: AnyUiDragSession));
    optional_requirement!("dragInteraction(_:session:willEndWith:)" fn drag_interaction_session_will_end_with(&self, main: MainThread, interaction: UiDragInteraction, session: AnyUiDragSession, operation: UiDropOperation));
    optional_requirement!("dragInteraction(_:willAnimateLiftWith:session:)" fn drag_interaction_will_animate_lift_with_session(&self, main: MainThread, interaction: UiDragInteraction, animator: AnyUiDragAnimating, session: AnyUiDragSession));
}

/// `UIKit.UIDragItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIDragItem", main_actor))]
pub struct UiDragItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDragItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDragItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDragItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDragItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDragItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDragItem {
    /// `UIKit.UIDragItem.init(itemProvider:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(itemProvider:)"))]
    pub fn with_item_provider(main: MainThread, item_provider: &NsItemProvider) -> UiDragItem {
        let _ = item_provider;
        main.never()
    }

    /// `UIKit.UIDragItem.itemProvider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemProvider"))]
    pub fn item_provider(&self) -> NsItemProvider {
        match self.absent {}
    }

    /// `UIKit.UIDragItem.setNeedsDropPreviewUpdate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsDropPreviewUpdate()"))]
    pub fn set_needs_drop_preview_update(&self) {
        match self.absent {}
    }

    /// `UIKit.UIDragItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDragItem {
        main.never()
    }
}

/// `UIKit.UIDragPreview`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDragPreview", main_actor)
)]
pub struct UiDragPreview {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDragPreview {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDragPreview {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDragPreview`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDragPreview> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDragPreview) -> bool {
        let _ = other;
        match self.absent {}
    }
}
