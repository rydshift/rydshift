// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextLayoutManager {
    /// `UIKit.NSTextLayoutManager.baseWritingDirection(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "baseWritingDirection(at:)"))]
    pub fn base_writing_direction(
        &self,
        location: &AnyNsTextLocation,
    ) -> NsTextSelectionNavigationWritingDirection {
        let _ = location;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.lineFragmentRange(for:inContainerAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "lineFragmentRange(for:inContainerAt:)")
    )]
    pub fn line_fragment_range(
        &self,
        point: CgPoint,
        location: &AnyNsTextLocation,
    ) -> Option<NsTextRange> {
        let _ = (point, location);
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.textLayoutOrientation(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textLayoutOrientation(at:)"))]
    pub fn text_layout_orientation(
        &self,
        location: &AnyNsTextLocation,
    ) -> NsTextSelectionNavigationLayoutOrientation {
        let _ = location;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.NSTextLayoutManager.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `any UIKit.NSTextLayoutManagerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSTextLayoutManagerDelegate")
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
    /// An object that conforms to `UIKit.NSTextLayoutManagerDelegate` by `value`'s impl of `NsTextLayoutManagerDelegate`, holding `value` until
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

/// `UIKit.NSTextLayoutManagerDelegate`, which a type conforms to through an adapter: `AnyNsTextLayoutManagerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.NSTextLayoutManagerDelegate")
)]
pub trait NsTextLayoutManagerDelegate: Sized + 'static {}

/// `UIKit.NSTextLayoutManager.SegmentOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSTextLayoutManager.SegmentOptions", options)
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
    /// `UIKit.NSTextLayoutManager.SegmentOptions.rangeNotRequired`.
    pub const RANGE_NOT_REQUIRED: NsTextLayoutManagerSegmentOptions =
        NsTextLayoutManagerSegmentOptions(1);

    /// `UIKit.NSTextLayoutManager.SegmentOptions.middleFragmentsExcluded`.
    pub const MIDDLE_FRAGMENTS_EXCLUDED: NsTextLayoutManagerSegmentOptions =
        NsTextLayoutManagerSegmentOptions(2);

    /// `UIKit.NSTextLayoutManager.SegmentOptions.headSegmentExtended`.
    pub const HEAD_SEGMENT_EXTENDED: NsTextLayoutManagerSegmentOptions =
        NsTextLayoutManagerSegmentOptions(4);

    /// `UIKit.NSTextLayoutManager.SegmentOptions.tailSegmentExtended`.
    pub const TAIL_SEGMENT_EXTENDED: NsTextLayoutManagerSegmentOptions =
        NsTextLayoutManagerSegmentOptions(8);

    /// `UIKit.NSTextLayoutManager.SegmentOptions.upstreamAffinity`.
    pub const UPSTREAM_AFFINITY: NsTextLayoutManagerSegmentOptions =
        NsTextLayoutManagerSegmentOptions(16);
}

/// `UIKit.NSTextLayoutManager.SegmentType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.NSTextLayoutManager.SegmentType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextLayoutManagerSegmentType(pub isize);

impl NsTextLayoutManagerSegmentType {
    /// `UIKit.NSTextLayoutManager.SegmentType.standard`.
    pub const STANDARD: NsTextLayoutManagerSegmentType = NsTextLayoutManagerSegmentType(0);

    /// `UIKit.NSTextLayoutManager.SegmentType.selection`.
    pub const SELECTION: NsTextLayoutManagerSegmentType = NsTextLayoutManagerSegmentType(1);

    /// `UIKit.NSTextLayoutManager.SegmentType.highlight`.
    pub const HIGHLIGHT: NsTextLayoutManagerSegmentType = NsTextLayoutManagerSegmentType(2);
}

/// `any UIKit.NSTextLayoutOrientationProvider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSTextLayoutOrientationProvider")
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

/// `UIKit.NSTextLineFragment`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.NSTextLineFragment"))]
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

    /// The value, where `object` is a `UIKit.NSTextLineFragment`.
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
