// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIContextMenuInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIContextMenuInteraction", main_actor)
)]
pub struct UiContextMenuInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiContextMenuInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiContextMenuInteraction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIContextMenuInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiContextMenuInteraction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiContextMenuInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiContextMenuInteraction {
    /// `UIKit.UIContextMenuInteraction.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiContextMenuInteractionDelegate> {
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.menuAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuAppearance"))]
    pub fn menu_appearance(&self) -> UiContextMenuInteractionAppearance {
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.init(delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(delegate:)"))]
    pub fn with_delegate(
        main: MainThread,
        delegate: &AnyUiContextMenuInteractionDelegate,
    ) -> UiContextMenuInteraction {
        let _ = delegate;
        main.never()
    }

    /// `UIKit.UIContextMenuInteraction.location(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "location(in:)"))]
    pub fn location(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.updateVisibleMenu(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateVisibleMenu(_:)", callback = "during")
    )]
    pub fn update_visible_menu(&self, block: Box<dyn FnMut(UiMenu) -> UiMenu>) {
        let _ = block;
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.dismissMenu()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissMenu()"))]
    pub fn dismiss_menu(&self) {
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.willMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willMove(to:)"))]
    pub fn will_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIContextMenuInteraction.didMove(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didMove(to:)"))]
    pub fn did_move(&self, view: Option<&UiView>) {
        let _ = view;
        match self.absent {}
    }
}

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
