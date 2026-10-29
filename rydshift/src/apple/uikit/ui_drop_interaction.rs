// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIDropInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDropInteraction", main_actor)
)]
pub struct UiDropInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDropInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDropInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDropInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDropInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDropInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDropInteraction {
    /// `UIKit.UIDropInteraction.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: &AnyUiDropInteractionDelegate,
    ) -> UiDropInteraction {
        let _ = delegate;
        main.never()
    }

    /// `UIKit.UIDropInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiDropInteractionDelegate> {
        match self.absent {}
    }

    /// `UIKit.UIDropInteraction.allowsSimultaneousDropSessions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsSimultaneousDropSessions")
    )]
    pub fn allows_simultaneous_drop_sessions(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDropInteraction.allowsSimultaneousDropSessions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsSimultaneousDropSessions", set)
    )]
    pub fn set_allows_simultaneous_drop_sessions(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDropInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDropInteraction {
        main.never()
    }

    /// `UIKit.UIDropInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIDropInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIDropInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `any UIKit.UIDropInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIDropInteractionDelegate", main_actor)
)]
pub struct AnyUiDropInteractionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiDropInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiDropInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiDropInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
    optional_requirement!("dropInteraction(_:canHandle:)" fn drop_interaction_can_handle(&self, main: MainThread, interaction: UiDropInteraction, session: AnyUiDropSession) -> bool);
    optional_requirement!("dropInteraction(_:concludeDrop:)" fn drop_interaction_conclude_drop(&self, main: MainThread, interaction: UiDropInteraction, session: AnyUiDropSession));
    optional_requirement!("dropInteraction(_:item:willAnimateDropWith:)" fn drop_interaction_item_will_animate_drop_with(&self, main: MainThread, interaction: UiDropInteraction, item: UiDragItem, animator: AnyUiDragAnimating));
    optional_requirement!("dropInteraction(_:performDrop:)" fn drop_interaction_perform_drop(&self, main: MainThread, interaction: UiDropInteraction, session: AnyUiDropSession));
    optional_requirement!("dropInteraction(_:previewForDropping:withDefault:)" fn drop_interaction_preview_for_dropping_with_default(&self, main: MainThread, interaction: UiDropInteraction, item: UiDragItem, default_preview: UiTargetedDragPreview) -> Option<UiTargetedDragPreview>);
    optional_requirement!("dropInteraction(_:sessionDidEnd:)" fn drop_interaction_session_did_end(&self, main: MainThread, interaction: UiDropInteraction, session: AnyUiDropSession));
    optional_requirement!("dropInteraction(_:sessionDidEnter:)" fn drop_interaction_session_did_enter(&self, main: MainThread, interaction: UiDropInteraction, session: AnyUiDropSession));
    optional_requirement!("dropInteraction(_:sessionDidExit:)" fn drop_interaction_session_did_exit(&self, main: MainThread, interaction: UiDropInteraction, session: AnyUiDropSession));
    optional_requirement!("dropInteraction(_:sessionDidUpdate:)" fn drop_interaction_session_did_update(&self, main: MainThread, interaction: UiDropInteraction, session: AnyUiDropSession) -> UiDropProposal);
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
