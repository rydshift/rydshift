// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTokenFieldCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTokenFieldCell", main_actor)
)]
pub struct NsTokenFieldCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTokenFieldCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTokenFieldCell {
    /// The value as a `AppKit.NSTextFieldCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_field_cell(&self) -> NsTextFieldCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTokenFieldCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTokenFieldCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTokenFieldCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTokenFieldCell {
    /// `AppKit.NSTokenFieldCell.tokenStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenStyle"))]
    pub fn token_style(&self) -> NsTokenFieldTokenStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTokenFieldCell.tokenStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenStyle", set))]
    pub fn set_token_style(&self, value: NsTokenFieldTokenStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTokenFieldCell.completionDelay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completionDelay"))]
    pub fn completion_delay(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTokenFieldCell.completionDelay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completionDelay", set))]
    pub fn set_completion_delay(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTokenFieldCell.defaultCompletionDelay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultCompletionDelay")
    )]
    pub fn default_completion_delay(main: MainThread) -> f64 {
        main.never()
    }

    /// `AppKit.NSTokenFieldCell.tokenizingCharacterSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenizingCharacterSet"))]
    pub fn tokenizing_character_set(&self) -> Option<CharacterSet> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTokenFieldCell.tokenizingCharacterSet`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tokenizingCharacterSet", set)
    )]
    pub fn set_tokenizing_character_set(&self, value: Option<&CharacterSet>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTokenFieldCell.defaultTokenizingCharacterSet`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultTokenizingCharacterSet")
    )]
    pub fn default_tokenizing_character_set(main: MainThread) -> CharacterSet {
        main.never()
    }

    /// `AppKit.NSTokenFieldCell.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTokenFieldCellDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTokenFieldCell.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTokenFieldCellDelegate>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTokenFieldCell {
    /// `AppKit.NSTokenFieldCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsTokenFieldCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSTokenFieldCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsTokenFieldCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTokenFieldCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTokenFieldCell {
        main.never()
    }
}

/// `any AppKit.NSTokenFieldCellDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTokenFieldCellDelegate")
)]
pub struct AnyNsTokenFieldCellDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTokenFieldCellDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTokenFieldCellDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTokenFieldCellDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTokenFieldCellDelegate {
    /// An object that conforms to `AppKit.NSTokenFieldCellDelegate` by `value`'s impl of `NsTokenFieldCellDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTokenFieldCellDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsTokenFieldCellDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTokenFieldCellDelegate`, which a type conforms to through an adapter: `AnyNsTokenFieldCellDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSTokenFieldCellDelegate")
)]
pub trait NsTokenFieldCellDelegate: Sized + 'static {}

/// `any AppKit.NSTokenFieldDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTokenFieldDelegate")
)]
pub struct AnyNsTokenFieldDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTokenFieldDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTokenFieldDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTokenFieldDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}
