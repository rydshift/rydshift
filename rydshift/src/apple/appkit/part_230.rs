// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImageView {
    /// Sets `AppKit.NSImageView.defaultPreferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultPreferredImageDynamicRange", set)
    )]
    pub fn set_default_preferred_image_dynamic_range(main: MainThread, value: NsImageDynamicRange) {
        let _ = value;
        main.never()
    }

    /// `AppKit.NSImageView.preferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredImageDynamicRange")
    )]
    pub fn preferred_image_dynamic_range(&self) -> NsImageDynamicRange {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageView.preferredImageDynamicRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredImageDynamicRange", set)
    )]
    pub fn set_preferred_image_dynamic_range(&self, value: NsImageDynamicRange) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageView.imageDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageDynamicRange"))]
    pub fn image_dynamic_range(&self) -> NsImageDynamicRange {
        match self.absent {}
    }

    /// `AppKit.NSImageView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsImageView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSImageView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsImageView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSImageView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsImageView {
        main.never()
    }

    /// `AppKit.NSImageView.accessibilityLabel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLabel()"))]
    pub fn accessibility_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSImageView.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }
}

/// `AppKit.NSImageView.FrameStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSImageView.FrameStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsImageViewFrameStyle(pub usize);

impl NsImageViewFrameStyle {
    /// `AppKit.NSImageView.FrameStyle.none`.
    pub const NONE: NsImageViewFrameStyle = NsImageViewFrameStyle(0);

    /// `AppKit.NSImageView.FrameStyle.photo`.
    pub const PHOTO: NsImageViewFrameStyle = NsImageViewFrameStyle(1);

    /// `AppKit.NSImageView.FrameStyle.grayBezel`.
    pub const GRAY_BEZEL: NsImageViewFrameStyle = NsImageViewFrameStyle(2);

    /// `AppKit.NSImageView.FrameStyle.groove`.
    pub const GROOVE: NsImageViewFrameStyle = NsImageViewFrameStyle(3);

    /// `AppKit.NSImageView.FrameStyle.button`.
    pub const BUTTON: NsImageViewFrameStyle = NsImageViewFrameStyle(4);
}

/// `any AppKit.NSInputServerMouseTracker`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSInputServerMouseTracker")
)]
pub struct AnyNsInputServerMouseTracker {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsInputServerMouseTracker {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsInputServerMouseTracker {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsInputServerMouseTracker) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsInputServerMouseTracker {
    /// An object that conforms to `AppKit.NSInputServerMouseTracker` by `value`'s impl of `NsInputServerMouseTracker`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsInputServerMouseTracker>(
        main: MainThread,
        value: T,
    ) -> AnyNsInputServerMouseTracker {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSInputServerMouseTracker`, which a type conforms to through an adapter: `AnyNsInputServerMouseTracker::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSInputServerMouseTracker")
)]
pub trait NsInputServerMouseTracker: Sized + 'static {}

/// `any AppKit.NSInputServiceProvider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSInputServiceProvider")
)]
pub struct AnyNsInputServiceProvider {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsInputServiceProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsInputServiceProvider {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsInputServiceProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsInputServiceProvider {
    /// An object that conforms to `AppKit.NSInputServiceProvider` by `value`'s impl of `NsInputServiceProvider`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsInputServiceProvider>(main: MainThread, value: T) -> AnyNsInputServiceProvider {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSInputServiceProvider`, which a type conforms to through an adapter: `AnyNsInputServiceProvider::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSInputServiceProvider")
)]
pub trait NsInputServiceProvider: Sized + 'static {}

/// `AppKit.NSLayoutConstraint`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSLayoutConstraint"))]
pub struct NsLayoutConstraint {
    pub(crate) absent: Absent,
}

impl Clone for NsLayoutConstraint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLayoutConstraint {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSLayoutConstraint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsLayoutConstraint> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLayoutConstraint) -> bool {
        let _ = other;
        match self.absent {}
    }
}
