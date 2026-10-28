// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPanGestureRecognizer {
    /// `UIKit.UIPanGestureRecognizer.minimumNumberOfTouches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumNumberOfTouches"))]
    pub fn minimum_number_of_touches(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIPanGestureRecognizer.minimumNumberOfTouches`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumNumberOfTouches", set)
    )]
    pub fn set_minimum_number_of_touches(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPanGestureRecognizer.maximumNumberOfTouches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumNumberOfTouches"))]
    pub fn maximum_number_of_touches(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIPanGestureRecognizer.maximumNumberOfTouches`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumNumberOfTouches", set)
    )]
    pub fn set_maximum_number_of_touches(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPanGestureRecognizer.translation(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "translation(in:)"))]
    pub fn translation(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIPanGestureRecognizer.setTranslation(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTranslation(_:in:)"))]
    pub fn set_translation(&self, translation: CgPoint, view: Option<&UiView>) {
        let _ = (translation, view);
        match self.absent {}
    }

    /// `UIKit.UIPanGestureRecognizer.velocity(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "velocity(in:)"))]
    pub fn velocity(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIPanGestureRecognizer.allowedScrollTypesMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedScrollTypesMask"))]
    pub fn allowed_scroll_types_mask(&self) -> UiScrollTypeMask {
        match self.absent {}
    }

    /// Sets `UIKit.UIPanGestureRecognizer.allowedScrollTypesMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedScrollTypesMask", set)
    )]
    pub fn set_allowed_scroll_types_mask(&self, value: UiScrollTypeMask) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPanGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPanGestureRecognizer {
        main.never()
    }
}

impl UiPanGestureRecognizer {
    /// `UIKit.UIPanGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPanGestureRecognizer> {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UIPasteConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPasteConfiguration", main_actor)
)]
pub struct UiPasteConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPasteConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPasteConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPasteConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPasteConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPasteConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPasteConfiguration {
    /// `UIKit.UIPasteConfiguration.acceptableTypeIdentifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptableTypeIdentifiers"))]
    pub fn acceptable_type_identifiers(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPasteConfiguration.acceptableTypeIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "acceptableTypeIdentifiers", set)
    )]
    pub fn set_acceptable_type_identifiers(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPasteConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPasteConfiguration {
        main.never()
    }

    /// `UIKit.UIPasteConfiguration.init(acceptableTypeIdentifiers:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(acceptableTypeIdentifiers:)")
    )]
    pub fn with_acceptable_type_identifiers(
        main: MainThread,
        acceptable_type_identifiers: &[&str],
    ) -> UiPasteConfiguration {
        let _ = acceptable_type_identifiers;
        main.never()
    }

    /// `UIKit.UIPasteConfiguration.addAcceptableTypeIdentifiers(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addAcceptableTypeIdentifiers(_:)")
    )]
    pub fn add_acceptable_type_identifiers(&self, acceptable_type_identifiers: &[&str]) {
        let _ = acceptable_type_identifiers;
        match self.absent {}
    }

    /// `UIKit.UIPasteConfiguration.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPasteConfiguration> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIPasteConfiguration.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UIPasteConfiguration.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `any UIKit.UIPasteConfigurationSupporting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPasteConfigurationSupporting", main_actor)
)]
pub struct AnyUiPasteConfigurationSupporting {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPasteConfigurationSupporting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPasteConfigurationSupporting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPasteConfigurationSupporting) -> bool {
        let _ = other;
        match self.absent {}
    }
}
