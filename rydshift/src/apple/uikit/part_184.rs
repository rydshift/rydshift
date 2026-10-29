// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyUiDropInteractionDelegate {
    /// An object that conforms to `UIKit.UIDropInteractionDelegate` by `value`'s impl of `UiDropInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiDropInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiDropInteractionDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIDropInteractionDelegate`, which a type conforms to through an adapter: `AnyUiDropInteractionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIDropInteractionDelegate")
)]
pub trait UiDropInteractionDelegate: Sized + 'static {
    /// `UIKit.UIDropInteractionDelegate.dropInteraction(_:canHandle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dropInteraction(_:canHandle:)")
    )]
    fn drop_interaction_can_handle(
        &self,
        main: MainThread,
        interaction: UiDropInteraction,
        session: AnyUiDropSession,
    ) -> bool {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIDropInteractionDelegate.dropInteraction(_:concludeDrop:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dropInteraction(_:concludeDrop:)")
    )]
    fn drop_interaction_conclude_drop(
        &self,
        main: MainThread,
        interaction: UiDropInteraction,
        session: AnyUiDropSession,
    ) {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIDropInteractionDelegate.dropInteraction(_:item:willAnimateDropWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dropInteraction(_:item:willAnimateDropWith:)")
    )]
    fn drop_interaction_item_will_animate_drop_with(
        &self,
        main: MainThread,
        interaction: UiDropInteraction,
        item: UiDragItem,
        animator: AnyUiDragAnimating,
    ) {
        let _ = (interaction, item, animator);
        main.never()
    }

    /// `UIKit.UIDropInteractionDelegate.dropInteraction(_:performDrop:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dropInteraction(_:performDrop:)")
    )]
    fn drop_interaction_perform_drop(
        &self,
        main: MainThread,
        interaction: UiDropInteraction,
        session: AnyUiDropSession,
    ) {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIDropInteractionDelegate.dropInteraction(_:previewForDropping:withDefault:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dropInteraction(_:previewForDropping:withDefault:)")
    )]
    fn drop_interaction_preview_for_dropping_with_default(
        &self,
        main: MainThread,
        interaction: UiDropInteraction,
        item: UiDragItem,
        default_preview: UiTargetedDragPreview,
    ) -> Option<UiTargetedDragPreview> {
        let _ = (interaction, item, default_preview);
        main.never()
    }

    /// `UIKit.UIDropInteractionDelegate.dropInteraction(_:sessionDidEnd:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dropInteraction(_:sessionDidEnd:)")
    )]
    fn drop_interaction_session_did_end(
        &self,
        main: MainThread,
        interaction: UiDropInteraction,
        session: AnyUiDropSession,
    ) {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIDropInteractionDelegate.dropInteraction(_:sessionDidEnter:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dropInteraction(_:sessionDidEnter:)")
    )]
    fn drop_interaction_session_did_enter(
        &self,
        main: MainThread,
        interaction: UiDropInteraction,
        session: AnyUiDropSession,
    ) {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIDropInteractionDelegate.dropInteraction(_:sessionDidExit:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dropInteraction(_:sessionDidExit:)")
    )]
    fn drop_interaction_session_did_exit(
        &self,
        main: MainThread,
        interaction: UiDropInteraction,
        session: AnyUiDropSession,
    ) {
        let _ = (interaction, session);
        main.never()
    }

    /// `UIKit.UIDropInteractionDelegate.dropInteraction(_:sessionDidUpdate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "dropInteraction(_:sessionDidUpdate:)")
    )]
    fn drop_interaction_session_did_update(
        &self,
        main: MainThread,
        interaction: UiDropInteraction,
        session: AnyUiDropSession,
    ) -> UiDropProposal {
        let _ = (interaction, session);
        main.never()
    }
}

/// `UIKit.UIDropOperation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIDropOperation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiDropOperation(pub usize);

impl UiDropOperation {
    /// `UIKit.UIDropOperation.cancel`.
    pub const CANCEL: UiDropOperation = UiDropOperation(0);

    /// `UIKit.UIDropOperation.forbidden`.
    pub const FORBIDDEN: UiDropOperation = UiDropOperation(1);

    /// `UIKit.UIDropOperation.copy`.
    pub const COPY: UiDropOperation = UiDropOperation(2);

    /// `UIKit.UIDropOperation.move`.
    pub const MOVE: UiDropOperation = UiDropOperation(3);
}

/// `UIKit.UIDropProposal`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDropProposal", main_actor)
)]
pub struct UiDropProposal {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDropProposal {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDropProposal {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDropProposal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDropProposal> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDropProposal) -> bool {
        let _ = other;
        match self.absent {}
    }
}
