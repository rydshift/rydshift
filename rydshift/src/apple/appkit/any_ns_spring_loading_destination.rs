// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSSpringLoadingDestination`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSSpringLoadingDestination")
)]
pub struct AnyNsSpringLoadingDestination {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSpringLoadingDestination {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSpringLoadingDestination {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSpringLoadingDestination) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsSpringLoadingDestination {
    /// An object that conforms to `AppKit.NSSpringLoadingDestination` by `value`'s impl of `NsSpringLoadingDestination`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsSpringLoadingDestination>(
        main: MainThread,
        value: T,
    ) -> AnyNsSpringLoadingDestination {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSSpringLoadingDestination`, which a type conforms to through an adapter: `AnyNsSpringLoadingDestination::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSSpringLoadingDestination")
)]
pub trait NsSpringLoadingDestination: Sized + 'static {
    optional_requirement!("draggingEnded(_:)" fn dragging_ended(&self, main: MainThread, dragging_info: AnyNsDraggingInfo));

    /// `AppKit.NSSpringLoadingDestination.springLoadingActivated(_:draggingInfo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "springLoadingActivated(_:draggingInfo:)")
    )]
    fn spring_loading_activated(
        &self,
        main: MainThread,
        activated: bool,
        dragging_info: AnyNsDraggingInfo,
    );

    optional_requirement!("springLoadingEntered(_:)" fn spring_loading_entered(&self, main: MainThread, dragging_info: AnyNsDraggingInfo) -> NsSpringLoadingOptions);
    optional_requirement!("springLoadingExited(_:)" fn spring_loading_exited(&self, main: MainThread, dragging_info: AnyNsDraggingInfo));

    /// `AppKit.NSSpringLoadingDestination.springLoadingHighlightChanged(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "springLoadingHighlightChanged(_:)")
    )]
    fn spring_loading_highlight_changed(&self, main: MainThread, dragging_info: AnyNsDraggingInfo);

    optional_requirement!("springLoadingUpdated(_:)" fn spring_loading_updated(&self, main: MainThread, dragging_info: AnyNsDraggingInfo) -> NsSpringLoadingOptions);
}

/// `AppKit.NSSpringLoadingHighlight`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSSpringLoadingHighlight")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSpringLoadingHighlight(pub isize);

impl NsSpringLoadingHighlight {
    /// `AppKit.NSSpringLoadingHighlight.none`.
    pub const NONE: NsSpringLoadingHighlight = NsSpringLoadingHighlight(0);

    /// `AppKit.NSSpringLoadingHighlight.standard`.
    pub const STANDARD: NsSpringLoadingHighlight = NsSpringLoadingHighlight(1);

    /// `AppKit.NSSpringLoadingHighlight.emphasized`.
    pub const EMPHASIZED: NsSpringLoadingHighlight = NsSpringLoadingHighlight(2);
}

/// `AppKit.NSSpringLoadingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSSpringLoadingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSpringLoadingOptions(pub usize);

impl std::ops::BitOr for NsSpringLoadingOptions {
    type Output = NsSpringLoadingOptions;

    fn bitor(self, other: NsSpringLoadingOptions) -> NsSpringLoadingOptions {
        NsSpringLoadingOptions(self.0 | other.0)
    }
}

impl NsSpringLoadingOptions {
    /// `AppKit.NSSpringLoadingOptions.disabled`.
    pub const DISABLED: NsSpringLoadingOptions = NsSpringLoadingOptions(0);

    /// `AppKit.NSSpringLoadingOptions.enabled`.
    pub const ENABLED: NsSpringLoadingOptions = NsSpringLoadingOptions(1);

    /// `AppKit.NSSpringLoadingOptions.continuousActivation`.
    pub const CONTINUOUS_ACTIVATION: NsSpringLoadingOptions = NsSpringLoadingOptions(2);

    /// `AppKit.NSSpringLoadingOptions.noHover`.
    pub const NO_HOVER: NsSpringLoadingOptions = NsSpringLoadingOptions(8);
}

/// `AppKit.NSStackView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSStackView", main_actor)
)]
pub struct NsStackView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsStackView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsStackView {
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

    /// The value, where `object` is a `AppKit.NSStackView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStackView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStackView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
