// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSScrubberArrangedView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrubberArrangedView", main_actor)
)]
pub struct NsScrubberArrangedView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrubberArrangedView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrubberArrangedView {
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

    /// The value, where `object` is a `AppKit.NSScrubberArrangedView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrubberArrangedView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrubberArrangedView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrubberArrangedView {
    /// `AppKit.NSScrubberArrangedView.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected"))]
    pub fn is_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubberArrangedView.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected", set))]
    pub fn set_is_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubberArrangedView.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubberArrangedView.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubberArrangedView.apply(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "apply(_:)"))]
    pub fn apply(&self, layout_attributes: &NsScrubberLayoutAttributes) {
        let _ = layout_attributes;
        match self.absent {}
    }

    /// `AppKit.NSScrubberArrangedView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsScrubberArrangedView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSScrubberArrangedView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsScrubberArrangedView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScrubberArrangedView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScrubberArrangedView {
        main.never()
    }
}

/// `any AppKit.NSScrubberDataSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSScrubberDataSource")
)]
pub struct AnyNsScrubberDataSource {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsScrubberDataSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsScrubberDataSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsScrubberDataSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsScrubberDataSource {
    /// An object that conforms to `AppKit.NSScrubberDataSource` by `value`'s impl of `NsScrubberDataSource`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsScrubberDataSource>(main: MainThread, value: T) -> AnyNsScrubberDataSource {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSScrubberDataSource`, which a type conforms to through an adapter: `AnyNsScrubberDataSource::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSScrubberDataSource")
)]
pub trait NsScrubberDataSource: Sized + 'static {
    /// `AppKit.NSScrubberDataSource.numberOfItems(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "numberOfItems(for:)"))]
    fn number_of_items(&self, main: MainThread, scrubber: NsScrubber) -> isize;

    /// `AppKit.NSScrubberDataSource.scrubber(_:viewForItemAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "scrubber(_:viewForItemAt:)")
    )]
    fn scrubber(&self, main: MainThread, scrubber: NsScrubber, index: isize) -> NsScrubberItemView;
}

/// `any AppKit.NSScrubberDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSScrubberDelegate"))]
pub struct AnyNsScrubberDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsScrubberDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsScrubberDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsScrubberDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsScrubberDelegate {
    /// An object that conforms to `AppKit.NSScrubberDelegate` by `value`'s impl of `NsScrubberDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsScrubberDelegate>(main: MainThread, value: T) -> AnyNsScrubberDelegate {
        let _ = value;
        main.never()
    }
}
