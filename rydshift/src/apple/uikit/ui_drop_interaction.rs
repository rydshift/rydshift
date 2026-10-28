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

/// `UIKit.UIDropOperation`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIDropOperation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDropOperation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancel"))]
    Cancel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "forbidden"))]
    Forbidden,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "copy"))]
    Copy,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "move"))]
    Move,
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
}

/// `UIKit.UIDropSessionProgressIndicatorStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIDropSessionProgressIndicatorStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDropSessionProgressIndicatorStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
}
