// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.NSCollectionLayoutEdgeSpacing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSCollectionLayoutEdgeSpacing", main_actor)
)]
pub struct NsCollectionLayoutEdgeSpacing {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutEdgeSpacing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutEdgeSpacing {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSCollectionLayoutEdgeSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutEdgeSpacing> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutEdgeSpacing) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionLayoutEdgeSpacing {
    /// `UIKit.NSCollectionLayoutEdgeSpacing.init(leading:top:trailing:bottom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(leading:top:trailing:bottom:)")
    )]
    pub fn with_leading_top_trailing_bottom(
        main: MainThread,
        leading: Option<&NsCollectionLayoutSpacing>,
        top: Option<&NsCollectionLayoutSpacing>,
        trailing: Option<&NsCollectionLayoutSpacing>,
        bottom: Option<&NsCollectionLayoutSpacing>,
    ) -> NsCollectionLayoutEdgeSpacing {
        let _ = (leading, top, trailing, bottom);
        main.never()
    }

    /// `UIKit.NSCollectionLayoutEdgeSpacing.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leading"))]
    pub fn leading(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutEdgeSpacing.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "top"))]
    pub fn top(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutEdgeSpacing.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailing"))]
    pub fn trailing(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutEdgeSpacing.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottom"))]
    pub fn bottom(&self) -> Option<NsCollectionLayoutSpacing> {
        match self.absent {}
    }

    /// `UIKit.NSCollectionLayoutEdgeSpacing.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionLayoutEdgeSpacing {
        main.never()
    }
}

/// `any UIKit.NSCollectionLayoutEnvironment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.NSCollectionLayoutEnvironment", main_actor)
)]
pub struct AnyNsCollectionLayoutEnvironment {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyNsCollectionLayoutEnvironment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyNsCollectionLayoutEnvironment {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCollectionLayoutEnvironment) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.NSCollectionLayoutGroup`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.NSCollectionLayoutGroup", main_actor)
)]
pub struct NsCollectionLayoutGroup {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutGroup {
    /// The value as a `UIKit.NSCollectionLayoutItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_collection_layout_item(&self) -> NsCollectionLayoutItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.NSCollectionLayoutGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}
