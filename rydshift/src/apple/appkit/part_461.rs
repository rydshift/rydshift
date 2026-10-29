// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextInputContext {
    /// `AppKit.NSTextInputContext.discardMarkedText()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discardMarkedText()"))]
    pub fn discard_marked_text(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.invalidateCharacterCoordinates()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidateCharacterCoordinates()")
    )]
    pub fn invalidate_character_coordinates(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.textInputClientWillStartScrollingOrZooming()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textInputClientWillStartScrollingOrZooming()")
    )]
    pub fn text_input_client_will_start_scrolling_or_zooming(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.textInputClientDidEndScrollingOrZooming()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textInputClientDidEndScrollingOrZooming()")
    )]
    pub fn text_input_client_did_end_scrolling_or_zooming(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.textInputClientDidUpdateSelection()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "textInputClientDidUpdateSelection()",
            available = "macOS 15.4"
        )
    )]
    pub fn text_input_client_did_update_selection(&self, since: SinceMacos15_4) {
        let _ = since;
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.textInputClientDidScroll()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "textInputClientDidScroll()", available = "macOS 15.4")
    )]
    pub fn text_input_client_did_scroll(&self, since: SinceMacos15_4) {
        let _ = since;
        match self.absent {}
    }

    /// `AppKit.NSTextInputContext.keyboardSelectionDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "keyboardSelectionDidChangeNotification")
    )]
    pub fn keyboard_selection_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }
}

/// `AppKit.NSTextInputTraitType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSTextInputTraitType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextInputTraitType(pub isize);

impl NsTextInputTraitType {
    /// `AppKit.NSTextInputTraitType.default`.
    pub const DEFAULT: NsTextInputTraitType = NsTextInputTraitType(0);

    /// `AppKit.NSTextInputTraitType.no`.
    pub const NO: NsTextInputTraitType = NsTextInputTraitType(1);

    /// `AppKit.NSTextInputTraitType.yes`.
    pub const YES: NsTextInputTraitType = NsTextInputTraitType(2);
}

/// `any AppKit.NSTextInputTraits`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSTextInputTraits"))]
pub struct AnyNsTextInputTraits {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextInputTraits {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextInputTraits {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextInputTraits) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTextInputTraits {
    /// An object that conforms to `AppKit.NSTextInputTraits` by `value`'s impl of `NsTextInputTraits`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTextInputTraits>(main: MainThread, value: T) -> AnyNsTextInputTraits {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTextInputTraits`, which a type conforms to through an adapter: `AnyNsTextInputTraits::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSTextInputTraits"))]
pub trait NsTextInputTraits: Sized + 'static {}

/// `AppKit.NSTextInsertionIndicator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextInsertionIndicator", main_actor)
)]
pub struct NsTextInsertionIndicator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTextInsertionIndicator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTextInsertionIndicator {
    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextInsertionIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextInsertionIndicator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextInsertionIndicator) -> bool {
        let _ = other;
        match self.absent {}
    }
}
