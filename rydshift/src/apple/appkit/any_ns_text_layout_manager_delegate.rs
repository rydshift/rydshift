// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSTextLayoutManagerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextLayoutManagerDelegate")
)]
pub struct AnyNsTextLayoutManagerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextLayoutManagerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextLayoutManagerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextLayoutManagerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTextLayoutManagerDelegate {
    /// An object that conforms to `AppKit.NSTextLayoutManagerDelegate` by `value`'s impl of `NsTextLayoutManagerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTextLayoutManagerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsTextLayoutManagerDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSTextLayoutManagerDelegate`, which a type conforms to through an adapter: `AnyNsTextLayoutManagerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSTextLayoutManagerDelegate")
)]
pub trait NsTextLayoutManagerDelegate: Sized + 'static {}

/// `AppKit.NSTextLayoutManager.SegmentOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextLayoutManager.SegmentOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextLayoutManagerSegmentOptions(pub usize);

impl std::ops::BitOr for NsTextLayoutManagerSegmentOptions {
    type Output = NsTextLayoutManagerSegmentOptions;

    fn bitor(self, other: NsTextLayoutManagerSegmentOptions) -> NsTextLayoutManagerSegmentOptions {
        NsTextLayoutManagerSegmentOptions(self.0 | other.0)
    }
}

impl NsTextLayoutManagerSegmentOptions {
    /// `AppKit.NSTextLayoutManager.SegmentOptions.rangeNotRequired`.
    pub const RANGE_NOT_REQUIRED: NsTextLayoutManagerSegmentOptions =
        NsTextLayoutManagerSegmentOptions(1);

    /// `AppKit.NSTextLayoutManager.SegmentOptions.middleFragmentsExcluded`.
    pub const MIDDLE_FRAGMENTS_EXCLUDED: NsTextLayoutManagerSegmentOptions =
        NsTextLayoutManagerSegmentOptions(2);

    /// `AppKit.NSTextLayoutManager.SegmentOptions.headSegmentExtended`.
    pub const HEAD_SEGMENT_EXTENDED: NsTextLayoutManagerSegmentOptions =
        NsTextLayoutManagerSegmentOptions(4);

    /// `AppKit.NSTextLayoutManager.SegmentOptions.tailSegmentExtended`.
    pub const TAIL_SEGMENT_EXTENDED: NsTextLayoutManagerSegmentOptions =
        NsTextLayoutManagerSegmentOptions(8);

    /// `AppKit.NSTextLayoutManager.SegmentOptions.upstreamAffinity`.
    pub const UPSTREAM_AFFINITY: NsTextLayoutManagerSegmentOptions =
        NsTextLayoutManagerSegmentOptions(16);
}

/// `AppKit.NSTextLayoutManager.SegmentType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextLayoutManager.SegmentType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextLayoutManagerSegmentType(pub isize);

impl NsTextLayoutManagerSegmentType {
    /// `AppKit.NSTextLayoutManager.SegmentType.standard`.
    pub const STANDARD: NsTextLayoutManagerSegmentType = NsTextLayoutManagerSegmentType(0);

    /// `AppKit.NSTextLayoutManager.SegmentType.selection`.
    pub const SELECTION: NsTextLayoutManagerSegmentType = NsTextLayoutManagerSegmentType(1);

    /// `AppKit.NSTextLayoutManager.SegmentType.highlight`.
    pub const HIGHLIGHT: NsTextLayoutManagerSegmentType = NsTextLayoutManagerSegmentType(2);
}

/// `any AppKit.NSTextLayoutOrientationProvider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSTextLayoutOrientationProvider")
)]
pub struct AnyNsTextLayoutOrientationProvider {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextLayoutOrientationProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextLayoutOrientationProvider {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextLayoutOrientationProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSTextLineFragment`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextLineFragment"))]
pub struct NsTextLineFragment {
    pub(crate) absent: Absent,
}

impl Clone for NsTextLineFragment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextLineFragment {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextLineFragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextLineFragment> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextLineFragment) -> bool {
        let _ = other;
        match self.absent {}
    }
}
