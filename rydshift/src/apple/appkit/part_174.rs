// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDraggingContext {
    /// `AppKit.NSDraggingContext.outsideApplication`.
    pub const OUTSIDE_APPLICATION: NsDraggingContext = NsDraggingContext(0);

    /// `AppKit.NSDraggingContext.withinApplication`.
    pub const WITHIN_APPLICATION: NsDraggingContext = NsDraggingContext(1);
}

/// `any AppKit.NSDraggingDestination`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSDraggingDestination")
)]
pub struct AnyNsDraggingDestination {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsDraggingDestination {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsDraggingDestination {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsDraggingDestination) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsDraggingDestination {
    /// An object that conforms to `AppKit.NSDraggingDestination` by `value`'s impl of `NsDraggingDestination`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsDraggingDestination>(main: MainThread, value: T) -> AnyNsDraggingDestination {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSDraggingDestination`, which a type conforms to through an adapter: `AnyNsDraggingDestination::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSDraggingDestination")
)]
pub trait NsDraggingDestination: Sized + 'static {
    /// `AppKit.NSDraggingDestination.concludeDragOperation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "concludeDragOperation(_:)")
    )]
    fn conclude_drag_operation(&self, main: MainThread, sender: Option<AnyNsDraggingInfo>) {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSDraggingDestination.draggingEnded(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "draggingEnded(_:)"))]
    fn dragging_ended(&self, main: MainThread, sender: AnyNsDraggingInfo) {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSDraggingDestination.draggingEntered(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "draggingEntered(_:)"))]
    fn dragging_entered(&self, main: MainThread, sender: AnyNsDraggingInfo) -> NsDragOperation {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSDraggingDestination.draggingExited(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "draggingExited(_:)"))]
    fn dragging_exited(&self, main: MainThread, sender: Option<AnyNsDraggingInfo>) {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSDraggingDestination.draggingUpdated(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "draggingUpdated(_:)"))]
    fn dragging_updated(&self, main: MainThread, sender: AnyNsDraggingInfo) -> NsDragOperation {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSDraggingDestination.performDragOperation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "performDragOperation(_:)")
    )]
    fn perform_drag_operation(&self, main: MainThread, sender: AnyNsDraggingInfo) -> bool {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSDraggingDestination.prepareForDragOperation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "prepareForDragOperation(_:)")
    )]
    fn prepare_for_drag_operation(&self, main: MainThread, sender: AnyNsDraggingInfo) -> bool {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSDraggingDestination.updateDraggingItemsForDrag(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "updateDraggingItemsForDrag(_:)")
    )]
    fn update_dragging_items_for_drag(&self, main: MainThread, sender: Option<AnyNsDraggingInfo>) {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSDraggingDestination.wantsPeriodicDraggingUpdates()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "wantsPeriodicDraggingUpdates()")
    )]
    fn wants_periodic_dragging_updates(&self, main: MainThread) -> bool {
        main.never()
    }
}

/// `AppKit.NSDraggingFormation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSDraggingFormation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDraggingFormation(pub isize);

impl NsDraggingFormation {
    /// `AppKit.NSDraggingFormation.default`.
    pub const DEFAULT: NsDraggingFormation = NsDraggingFormation(0);

    /// `AppKit.NSDraggingFormation.none`.
    pub const NONE: NsDraggingFormation = NsDraggingFormation(1);

    /// `AppKit.NSDraggingFormation.pile`.
    pub const PILE: NsDraggingFormation = NsDraggingFormation(2);

    /// `AppKit.NSDraggingFormation.list`.
    pub const LIST: NsDraggingFormation = NsDraggingFormation(3);

    /// `AppKit.NSDraggingFormation.stack`.
    pub const STACK: NsDraggingFormation = NsDraggingFormation(4);
}

/// `AppKit.NSDraggingImageComponent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDraggingImageComponent")
)]
pub struct NsDraggingImageComponent {
    pub(crate) absent: Absent,
}

impl Clone for NsDraggingImageComponent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDraggingImageComponent {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDraggingImageComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDraggingImageComponent> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDraggingImageComponent) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDraggingImageComponent {
    /// `AppKit.NSDraggingImageComponent.init(key:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(key:)"))]
    pub fn with_key(
        platform: Platform,
        key: &NsDraggingItemImageComponentKey,
    ) -> NsDraggingImageComponent {
        let _ = key;
        platform.never()
    }

    /// `AppKit.NSDraggingImageComponent.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key"))]
    pub fn key(&self) -> NsDraggingItemImageComponentKey {
        match self.absent {}
    }

    /// Sets `AppKit.NSDraggingImageComponent.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key", set))]
    pub fn set_key(&self, value: &NsDraggingItemImageComponentKey) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDraggingImageComponent.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSDraggingImageComponent.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame", set))]
    pub fn set_frame(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }
}
