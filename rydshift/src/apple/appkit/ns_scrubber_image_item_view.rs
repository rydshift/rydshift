// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSScrubberImageItemView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrubberImageItemView", main_actor)
)]
pub struct NsScrubberImageItemView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrubberImageItemView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrubberImageItemView {
    /// The value as a `AppKit.NSScrubberItemView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_scrubber_item_view(&self) -> NsScrubberItemView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSScrubberArrangedView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_scrubber_arranged_view(&self) -> NsScrubberArrangedView {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSScrubberImageItemView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrubberImageItemView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrubberImageItemView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrubberImageItemView {
    /// `AppKit.NSScrubberImageItemView.imageView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageView"))]
    pub fn image_view(&self) -> NsImageView {
        match self.absent {}
    }

    /// `AppKit.NSScrubberImageItemView.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> NsImage {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubberImageItemView.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: &NsImage) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubberImageItemView.imageAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageAlignment"))]
    pub fn image_alignment(&self) -> NsImageAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSScrubberImageItemView.imageAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageAlignment", set))]
    pub fn set_image_alignment(&self, value: NsImageAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSScrubberImageItemView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsScrubberImageItemView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSScrubberImageItemView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsScrubberImageItemView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScrubberImageItemView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScrubberImageItemView {
        main.never()
    }
}

/// `AppKit.NSScrubberItemView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSScrubberItemView", main_actor)
)]
pub struct NsScrubberItemView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsScrubberItemView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsScrubberItemView {
    /// The value as a `AppKit.NSScrubberArrangedView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_scrubber_arranged_view(&self) -> NsScrubberArrangedView {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSScrubberItemView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsScrubberItemView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsScrubberItemView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsScrubberItemView {
    /// `AppKit.NSScrubberItemView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsScrubberItemView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSScrubberItemView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsScrubberItemView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSScrubberItemView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsScrubberItemView {
        main.never()
    }
}
