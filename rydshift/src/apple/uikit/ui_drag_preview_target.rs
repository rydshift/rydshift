// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIDragPreviewTarget`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDragPreviewTarget", main_actor)
)]
pub struct UiDragPreviewTarget {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDragPreviewTarget {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDragPreviewTarget {
    /// The value as a `UIKit.UIPreviewTarget`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_preview_target(&self) -> UiPreviewTarget {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDragPreviewTarget`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDragPreviewTarget> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDragPreviewTarget) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDragPreviewTarget {
    /// `UIKit.UIDragPreviewTarget.init(container:center:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(container:center:transform:)")
    )]
    pub fn with_container_center_transform(
        main: MainThread,
        container: &UiView,
        center: CgPoint,
        transform: CgAffineTransform,
    ) -> UiDragPreviewTarget {
        let _ = (container, center, transform);
        main.never()
    }

    /// `UIKit.UIDragPreviewTarget.init(container:center:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(container:center:)"))]
    pub fn with_container_center(
        main: MainThread,
        container: &UiView,
        center: CgPoint,
    ) -> UiDragPreviewTarget {
        let _ = (container, center);
        main.never()
    }
}

/// `any UIKit.UIDragSession`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIDragSession", main_actor)
)]
pub struct AnyUiDragSession {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiDragSession {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiDragSession {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiDragSession) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
