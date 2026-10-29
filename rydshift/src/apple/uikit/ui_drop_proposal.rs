// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiDropProposal {
    /// `UIKit.UIDropProposal.init(operation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(operation:)"))]
    pub fn with_operation(main: MainThread, operation: UiDropOperation) -> UiDropProposal {
        let _ = operation;
        main.never()
    }

    /// `UIKit.UIDropProposal.operation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "operation"))]
    pub fn operation(&self) -> UiDropOperation {
        match self.absent {}
    }

    /// `UIKit.UIDropProposal.isPrecise`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPrecise"))]
    pub fn is_precise(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDropProposal.isPrecise`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPrecise", set))]
    pub fn set_is_precise(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDropProposal.prefersFullSizePreview`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersFullSizePreview"))]
    pub fn prefers_full_size_preview(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDropProposal.prefersFullSizePreview`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "prefersFullSizePreview", set)
    )]
    pub fn set_prefers_full_size_preview(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDropProposal.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDropProposal {
        main.never()
    }
}

/// `any UIKit.UIDropSession`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIDropSession", main_actor)
)]
pub struct AnyUiDropSession {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiDropSession {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiDropSession {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiDropSession) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIDropSessionProgressIndicatorStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIDropSessionProgressIndicatorStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiDropSessionProgressIndicatorStyle(pub usize);

impl UiDropSessionProgressIndicatorStyle {
    /// `UIKit.UIDropSessionProgressIndicatorStyle.none`.
    pub const NONE: UiDropSessionProgressIndicatorStyle = UiDropSessionProgressIndicatorStyle(0);

    /// `UIKit.UIDropSessionProgressIndicatorStyle.default`.
    pub const DEFAULT: UiDropSessionProgressIndicatorStyle = UiDropSessionProgressIndicatorStyle(1);
}

/// `UIKit.UIDynamicAnimator`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIDynamicAnimator"))]
pub struct UiDynamicAnimator {
    pub(crate) absent: Absent,
}

impl Clone for UiDynamicAnimator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiDynamicAnimator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDynamicAnimator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDynamicAnimator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDynamicAnimator) -> bool {
        let _ = other;
        match self.absent {}
    }
}
