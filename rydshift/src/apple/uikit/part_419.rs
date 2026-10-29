// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextDropProposal {
    /// `UIKit.UITextDropProposal.dropAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropAction"))]
    pub fn drop_action(&self) -> UiTextDropProposalAction {
        match self.absent {}
    }

    /// Sets `UIKit.UITextDropProposal.dropAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropAction", set))]
    pub fn set_drop_action(&self, value: UiTextDropProposalAction) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextDropProposal.dropProgressMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropProgressMode"))]
    pub fn drop_progress_mode(&self) -> UiTextDropProposalProgressMode {
        match self.absent {}
    }

    /// Sets `UIKit.UITextDropProposal.dropProgressMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropProgressMode", set))]
    pub fn set_drop_progress_mode(&self, value: UiTextDropProposalProgressMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextDropProposal.useFastSameViewOperations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "useFastSameViewOperations"))]
    pub fn use_fast_same_view_operations(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextDropProposal.useFastSameViewOperations`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "useFastSameViewOperations", set)
    )]
    pub fn set_use_fast_same_view_operations(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextDropProposal.dropPerformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropPerformer"))]
    pub fn drop_performer(&self) -> UiTextDropProposalPerformer {
        match self.absent {}
    }

    /// Sets `UIKit.UITextDropProposal.dropPerformer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropPerformer", set))]
    pub fn set_drop_performer(&self, value: UiTextDropProposalPerformer) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextDropProposal.init(operation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(operation:)"))]
    pub fn with_operation(main: MainThread, operation: UiDropOperation) -> UiTextDropProposal {
        let _ = operation;
        main.never()
    }
}

/// `UIKit.UITextDropProposal.Action`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITextDropProposal.Action")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextDropProposalAction(pub usize);

impl UiTextDropProposalAction {
    /// `UIKit.UITextDropProposal.Action.insert`.
    pub const INSERT: UiTextDropProposalAction = UiTextDropProposalAction(0);

    /// `UIKit.UITextDropProposal.Action.replaceSelection`.
    pub const REPLACE_SELECTION: UiTextDropProposalAction = UiTextDropProposalAction(1);

    /// `UIKit.UITextDropProposal.Action.replaceAll`.
    pub const REPLACE_ALL: UiTextDropProposalAction = UiTextDropProposalAction(2);
}

/// `UIKit.UITextDropProposal.Performer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITextDropProposal.Performer")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextDropProposalPerformer(pub usize);

impl UiTextDropProposalPerformer {
    /// `UIKit.UITextDropProposal.Performer.view`.
    pub const VIEW: UiTextDropProposalPerformer = UiTextDropProposalPerformer(0);

    /// `UIKit.UITextDropProposal.Performer.delegate`.
    pub const DELEGATE: UiTextDropProposalPerformer = UiTextDropProposalPerformer(1);
}

/// `UIKit.UITextDropProposal.ProgressMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITextDropProposal.ProgressMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextDropProposalProgressMode(pub usize);

impl UiTextDropProposalProgressMode {
    /// `UIKit.UITextDropProposal.ProgressMode.system`.
    pub const SYSTEM: UiTextDropProposalProgressMode = UiTextDropProposalProgressMode(0);

    /// `UIKit.UITextDropProposal.ProgressMode.custom`.
    pub const CUSTOM: UiTextDropProposalProgressMode = UiTextDropProposalProgressMode(1);
}

/// `any UIKit.UITextDropRequest`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextDropRequest", main_actor)
)]
pub struct AnyUiTextDropRequest {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextDropRequest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextDropRequest {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextDropRequest) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UITextDroppable`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextDroppable", main_actor)
)]
pub struct AnyUiTextDroppable {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextDroppable {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextDroppable {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextDroppable) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UITextField`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextField", main_actor)
)]
pub struct UiTextField {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextField {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextField {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextField> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextField) -> bool {
        let _ = other;
        match self.absent {}
    }
}
