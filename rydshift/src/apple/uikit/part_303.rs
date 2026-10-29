// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiRefreshControl {
    /// `UIKit.UIRefreshControl.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiRefreshControl {
        let _ = (frame, primary_action);
        main.never()
    }
}

/// `UIKit.UIRegion`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIRegion", main_actor))]
pub struct UiRegion {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiRegion {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiRegion {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIRegion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiRegion> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiRegion) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiRegion {
    /// `UIKit.UIRegion.infinite`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "infinite"))]
    pub fn infinite(main: MainThread) -> UiRegion {
        main.never()
    }

    /// `UIKit.UIRegion.init(radius:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(radius:)"))]
    pub fn with_radius(main: MainThread, radius: f64) -> UiRegion {
        let _ = radius;
        main.never()
    }

    /// `UIKit.UIRegion.init(size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(size:)"))]
    pub fn with_size(main: MainThread, size: CgSize) -> UiRegion {
        let _ = size;
        main.never()
    }

    /// `UIKit.UIRegion.inverse()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "inverse()"))]
    pub fn inverse(&self) -> UiRegion {
        match self.absent {}
    }

    /// `UIKit.UIRegion.byUnion(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "byUnion(with:)"))]
    pub fn by_union(&self, region: &UiRegion) -> UiRegion {
        let _ = region;
        match self.absent {}
    }

    /// `UIKit.UIRegion.byDifference(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "byDifference(from:)"))]
    pub fn by_difference(&self, region: &UiRegion) -> UiRegion {
        let _ = region;
        match self.absent {}
    }

    /// `UIKit.UIRegion.byIntersection(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "byIntersection(with:)"))]
    pub fn by_intersection(&self, region: &UiRegion) -> UiRegion {
        let _ = region;
        match self.absent {}
    }

    /// `UIKit.UIRegion.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, point: CgPoint) -> bool {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UIRegion.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiRegion> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIRegion.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiRegion {
        main.never()
    }
}

impl UiRegion {
    /// `UIKit.UIRegion.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `UIKit.UIResponder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIResponder", main_actor)
)]
pub struct UiResponder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiResponder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiResponder {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiResponder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiResponder) -> bool {
        let _ = other;
        match self.absent {}
    }
}
