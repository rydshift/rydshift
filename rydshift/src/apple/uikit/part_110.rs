// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionLayoutSectionOrthogonalScrollingBehavior {
    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior.none`.
    pub const NONE: UiCollectionLayoutSectionOrthogonalScrollingBehavior =
        UiCollectionLayoutSectionOrthogonalScrollingBehavior(0);

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior.continuous`.
    pub const CONTINUOUS: UiCollectionLayoutSectionOrthogonalScrollingBehavior =
        UiCollectionLayoutSectionOrthogonalScrollingBehavior(1);

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior.continuousGroupLeadingBoundary`.
    pub const CONTINUOUS_GROUP_LEADING_BOUNDARY:
        UiCollectionLayoutSectionOrthogonalScrollingBehavior =
        UiCollectionLayoutSectionOrthogonalScrollingBehavior(2);

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior.paging`.
    pub const PAGING: UiCollectionLayoutSectionOrthogonalScrollingBehavior =
        UiCollectionLayoutSectionOrthogonalScrollingBehavior(3);

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior.groupPaging`.
    pub const GROUP_PAGING: UiCollectionLayoutSectionOrthogonalScrollingBehavior =
        UiCollectionLayoutSectionOrthogonalScrollingBehavior(4);

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingBehavior.groupPagingCentered`.
    pub const GROUP_PAGING_CENTERED: UiCollectionLayoutSectionOrthogonalScrollingBehavior =
        UiCollectionLayoutSectionOrthogonalScrollingBehavior(5);
}

/// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties",
        main_actor
    )
)]
pub struct UiCollectionLayoutSectionOrthogonalScrollingProperties {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionLayoutSectionOrthogonalScrollingProperties {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionLayoutSectionOrthogonalScrollingProperties {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(
        object: &NsObject,
    ) -> Option<UiCollectionLayoutSectionOrthogonalScrollingProperties> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(
        &self,
        other: &UiCollectionLayoutSectionOrthogonalScrollingProperties,
    ) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionLayoutSectionOrthogonalScrollingProperties {
    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.decelerationRate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decelerationRate"))]
    pub fn deceleration_rate(
        &self,
    ) -> UiCollectionLayoutSectionOrthogonalScrollingPropertiesDecelerationRate {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.decelerationRate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "decelerationRate", set))]
    pub fn set_deceleration_rate(
        &self,
        value: &UiCollectionLayoutSectionOrthogonalScrollingPropertiesDecelerationRate,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.bounce`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounce"))]
    pub fn bounce(&self) -> UiCollectionLayoutSectionOrthogonalScrollingPropertiesBounce {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.bounce`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounce", set))]
    pub fn set_bounce(&self, value: UiCollectionLayoutSectionOrthogonalScrollingPropertiesBounce) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionLayoutSectionOrthogonalScrollingProperties {
        main.never()
    }
}

/// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.Bounce`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        raw = "UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.Bounce"
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollectionLayoutSectionOrthogonalScrollingPropertiesBounce(pub isize);

impl UiCollectionLayoutSectionOrthogonalScrollingPropertiesBounce {
    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.Bounce.automatic`.
    pub const AUTOMATIC: UiCollectionLayoutSectionOrthogonalScrollingPropertiesBounce =
        UiCollectionLayoutSectionOrthogonalScrollingPropertiesBounce(0);

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.Bounce.always`.
    pub const ALWAYS: UiCollectionLayoutSectionOrthogonalScrollingPropertiesBounce =
        UiCollectionLayoutSectionOrthogonalScrollingPropertiesBounce(1);

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.Bounce.never`.
    pub const NEVER: UiCollectionLayoutSectionOrthogonalScrollingPropertiesBounce =
        UiCollectionLayoutSectionOrthogonalScrollingPropertiesBounce(2);
}

/// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.DecelerationRate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.DecelerationRate"
    )
)]
pub struct UiCollectionLayoutSectionOrthogonalScrollingPropertiesDecelerationRate {
    pub(crate) absent: Absent,
}

impl Clone for UiCollectionLayoutSectionOrthogonalScrollingPropertiesDecelerationRate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCollectionLayoutSectionOrthogonalScrollingPropertiesDecelerationRate {
    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.DecelerationRate.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(
        main: MainThread,
        raw_value: f64,
    ) -> UiCollectionLayoutSectionOrthogonalScrollingPropertiesDecelerationRate {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.DecelerationRate.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "automatic", main_actor)
    )]
    pub fn automatic(
        main: MainThread,
    ) -> UiCollectionLayoutSectionOrthogonalScrollingPropertiesDecelerationRate {
        main.never()
    }

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.DecelerationRate.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "normal", main_actor))]
    pub fn normal(
        main: MainThread,
    ) -> UiCollectionLayoutSectionOrthogonalScrollingPropertiesDecelerationRate {
        main.never()
    }

    /// `UIKit.UICollectionLayoutSectionOrthogonalScrollingProperties.DecelerationRate.fast`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fast", main_actor))]
    pub fn fast(
        main: MainThread,
    ) -> UiCollectionLayoutSectionOrthogonalScrollingPropertiesDecelerationRate {
        main.never()
    }
}
