// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSEvent.SwipeTrackingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSEvent.SwipeTrackingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsEventSwipeTrackingOptions(pub usize);

impl std::ops::BitOr for NsEventSwipeTrackingOptions {
    type Output = NsEventSwipeTrackingOptions;

    fn bitor(self, other: NsEventSwipeTrackingOptions) -> NsEventSwipeTrackingOptions {
        NsEventSwipeTrackingOptions(self.0 | other.0)
    }
}

impl NsEventSwipeTrackingOptions {
    /// `AppKit.NSEvent.SwipeTrackingOptions.lockDirection`.
    pub const LOCK_DIRECTION: NsEventSwipeTrackingOptions = NsEventSwipeTrackingOptions(1);

    /// `AppKit.NSEvent.SwipeTrackingOptions.clampGestureAmount`.
    pub const CLAMP_GESTURE_AMOUNT: NsEventSwipeTrackingOptions = NsEventSwipeTrackingOptions(2);
}

/// `AppKit.NSFilePromiseProvider`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSFilePromiseProvider"))]
pub struct NsFilePromiseProvider {
    pub(crate) absent: Absent,
}

impl Clone for NsFilePromiseProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFilePromiseProvider {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSFilePromiseProvider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFilePromiseProvider> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFilePromiseProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsFilePromiseProvider {
    /// `AppKit.NSFilePromiseProvider.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType"))]
    pub fn file_type(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSFilePromiseProvider.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType", set))]
    pub fn set_file_type(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFilePromiseProvider.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsFilePromiseProviderDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSFilePromiseProvider.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsFilePromiseProviderDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFilePromiseProvider.init(fileType:delegate:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(fileType:delegate:)"))]
    pub fn with_file_type_delegate(
        platform: Platform,
        file_type: &str,
        delegate: &AnyNsFilePromiseProviderDelegate,
    ) -> NsFilePromiseProvider {
        let _ = (file_type, delegate);
        platform.never()
    }

    /// `AppKit.NSFilePromiseProvider.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsFilePromiseProvider {
        platform.never()
    }

    /// `AppKit.NSFilePromiseProvider.writableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writableTypes(for:)"))]
    pub fn writable_types(&self, pasteboard: &NsPasteboard) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        match self.absent {}
    }

    /// `AppKit.NSFilePromiseProvider.writingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writingOptions(forType:pasteboard:)")
    )]
    pub fn writing_options(
        &self,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardWritingOptions {
        let _ = (type_, pasteboard);
        match self.absent {}
    }
}

/// `any AppKit.NSFilePromiseProviderDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSFilePromiseProviderDelegate")
)]
pub struct AnyNsFilePromiseProviderDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsFilePromiseProviderDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsFilePromiseProviderDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsFilePromiseProviderDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSFilePromiseReceiver`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSFilePromiseReceiver"))]
pub struct NsFilePromiseReceiver {
    pub(crate) absent: Absent,
}

impl Clone for NsFilePromiseReceiver {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFilePromiseReceiver {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSFilePromiseReceiver`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsFilePromiseReceiver> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsFilePromiseReceiver) -> bool {
        let _ = other;
        match self.absent {}
    }
}
