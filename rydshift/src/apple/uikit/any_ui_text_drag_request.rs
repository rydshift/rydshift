// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UITextDragRequest`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextDragRequest", main_actor)
)]
pub struct AnyUiTextDragRequest {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextDragRequest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextDragRequest {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextDragRequest) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UITextDraggable`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextDraggable", main_actor)
)]
pub struct AnyUiTextDraggable {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextDraggable {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextDraggable {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextDraggable) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UITextDropDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextDropDelegate", main_actor)
)]
pub struct AnyUiTextDropDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextDropDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextDropDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextDropDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTextDropDelegate {
    /// An object that conforms to `UIKit.UITextDropDelegate` by `value`'s impl of `UiTextDropDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTextDropDelegate>(main: MainThread, value: T) -> AnyUiTextDropDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITextDropDelegate`, which a type conforms to through an adapter: `AnyUiTextDropDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITextDropDelegate"))]
pub trait UiTextDropDelegate: Sized + 'static {}

/// `UIKit.UITextDropEditability`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITextDropEditability"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextDropEditability(pub usize);

impl UiTextDropEditability {
    /// `UIKit.UITextDropEditability.no`.
    pub const NO: UiTextDropEditability = UiTextDropEditability(0);

    /// `UIKit.UITextDropEditability.temporary`.
    pub const TEMPORARY: UiTextDropEditability = UiTextDropEditability(1);

    /// `UIKit.UITextDropEditability.yes`.
    pub const YES: UiTextDropEditability = UiTextDropEditability(2);
}

/// `UIKit.UITextDropProposal`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextDropProposal", main_actor)
)]
pub struct UiTextDropProposal {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextDropProposal {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextDropProposal {
    /// The value as a `UIKit.UIDropProposal`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_drop_proposal(&self) -> UiDropProposal {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextDropProposal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextDropProposal> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextDropProposal) -> bool {
        let _ = other;
        match self.absent {}
    }
}
