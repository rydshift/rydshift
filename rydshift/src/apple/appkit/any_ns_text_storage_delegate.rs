// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSTextStorageDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextStorageDelegate")
)]
pub struct AnyNsTextStorageDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextStorageDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextStorageDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextStorageDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTextStorageDelegate {
    /// An object that conforms to `AppKit.NSTextStorageDelegate` by `value`'s impl of `NsTextStorageDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTextStorageDelegate>(main: MainThread, value: T) -> AnyNsTextStorageDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTextStorageDelegate`, which a type conforms to through an adapter: `AnyNsTextStorageDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSTextStorageDelegate")
)]
pub trait NsTextStorageDelegate: Sized + 'static {}

/// `AppKit.NSTextStorageEditActions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextStorageEditActions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextStorageEditActions(pub usize);

impl std::ops::BitOr for NsTextStorageEditActions {
    type Output = NsTextStorageEditActions;

    fn bitor(self, other: NsTextStorageEditActions) -> NsTextStorageEditActions {
        NsTextStorageEditActions(self.0 | other.0)
    }
}

impl NsTextStorageEditActions {
    /// `AppKit.NSTextStorageEditActions.editedAttributes`.
    pub const EDITED_ATTRIBUTES: NsTextStorageEditActions = NsTextStorageEditActions(1);

    /// `AppKit.NSTextStorageEditActions.editedCharacters`.
    pub const EDITED_CHARACTERS: NsTextStorageEditActions = NsTextStorageEditActions(2);
}

/// `any AppKit.NSTextStorageObserving`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextStorageObserving")
)]
pub struct AnyNsTextStorageObserving {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextStorageObserving {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextStorageObserving {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextStorageObserving) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any AppKit.NSTextSuggestionsDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextSuggestionsDelegate", main_actor)
)]
pub struct AnyNsTextSuggestionsDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyNsTextSuggestionsDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyNsTextSuggestionsDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextSuggestionsDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSTextTab`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextTab"))]
pub struct NsTextTab {
    pub(crate) absent: Absent,
}

impl Clone for NsTextTab {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextTab {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextTab> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextTab) -> bool {
        let _ = other;
        match self.absent {}
    }
}
