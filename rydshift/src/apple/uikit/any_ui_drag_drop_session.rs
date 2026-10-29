// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIDragDropSession`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIDragDropSession", main_actor)
)]
pub struct AnyUiDragDropSession {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiDragDropSession {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiDragDropSession {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiDragDropSession) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIDragInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDragInteraction", main_actor)
)]
pub struct UiDragInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDragInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDragInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDragInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDragInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDragInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDragInteraction {
    /// `UIKit.UIDragInteraction.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: &AnyUiDragInteractionDelegate,
    ) -> UiDragInteraction {
        let _ = delegate;
        main.never()
    }

    /// `UIKit.UIDragInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiDragInteractionDelegate> {
        match self.absent {}
    }

    /// `UIKit.UIDragInteraction.allowsSimultaneousRecognitionDuringLift`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsSimultaneousRecognitionDuringLift")
    )]
    pub fn allows_simultaneous_recognition_during_lift(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDragInteraction.allowsSimultaneousRecognitionDuringLift`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsSimultaneousRecognitionDuringLift", set)
    )]
    pub fn set_allows_simultaneous_recognition_during_lift(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDragInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDragInteraction.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDragInteraction.isEnabledByDefault`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isEnabledByDefault"))]
    pub fn is_enabled_by_default(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIDragInteraction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDragInteraction {
        main.never()
    }

    /// `UIKit.UIDragInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIDragInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

impl UiDragInteraction {
    /// `UIKit.UIDragInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

/// `any UIKit.UIDragInteractionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIDragInteractionDelegate", main_actor)
)]
pub struct AnyUiDragInteractionDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiDragInteractionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiDragInteractionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiDragInteractionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiDragInteractionDelegate {
    /// An object that conforms to `UIKit.UIDragInteractionDelegate` by `value`'s impl of `UiDragInteractionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiDragInteractionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiDragInteractionDelegate {
        let _ = value;
        main.never()
    }
}
