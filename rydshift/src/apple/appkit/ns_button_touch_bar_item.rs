// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSButtonTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSButtonTouchBarItem", main_actor)
)]
pub struct NsButtonTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsButtonTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsButtonTouchBarItem {
    /// The value as a `AppKit.NSTouchBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_touch_bar_item(&self) -> NsTouchBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSButtonTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsButtonTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsButtonTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsButtonTouchBarItem {
    /// `AppKit.NSButtonTouchBarItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonTouchBarItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonTouchBarItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonTouchBarItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonTouchBarItem.bezelColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelColor"))]
    pub fn bezel_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonTouchBarItem.bezelColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelColor", set))]
    pub fn set_bezel_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonTouchBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonTouchBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSButtonTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel"))]
    pub fn customization_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSButtonTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel", set))]
    pub fn set_customization_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsButtonTouchBarItem {
    /// `AppKit.NSButtonTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsButtonTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSButtonTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsButtonTouchBarItem> {
        let _ = coder;
        main.never()
    }
}

/// `any AppKit.NSCandidateListTouchBarItemDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSCandidateListTouchBarItemDelegate")
)]
pub struct AnyNsCandidateListTouchBarItemDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCandidateListTouchBarItemDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCandidateListTouchBarItemDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCandidateListTouchBarItemDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsCandidateListTouchBarItemDelegate {
    /// An object that conforms to `AppKit.NSCandidateListTouchBarItemDelegate` by `value`'s impl of `NsCandidateListTouchBarItemDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsCandidateListTouchBarItemDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsCandidateListTouchBarItemDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSCandidateListTouchBarItemDelegate`, which a type conforms to through an adapter: `AnyNsCandidateListTouchBarItemDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSCandidateListTouchBarItemDelegate")
)]
pub trait NsCandidateListTouchBarItemDelegate: Sized + 'static {}
