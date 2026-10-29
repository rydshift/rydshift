// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFontWeight {
    /// `UIKit.UIFont.Weight.symbolWeight()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "symbolWeight()"))]
    pub fn symbol_weight(&self) -> UiImageSymbolWeight {
        match self.absent {}
    }

    /// `UIKit.UIFont.Weight.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: f64) -> UiFontWeight {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFont.Weight.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: f64) -> UiFontWeight {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFont.Weight.ultraLight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ultraLight"))]
    pub fn ultra_light(platform: Platform) -> UiFontWeight {
        platform.never()
    }

    /// `UIKit.UIFont.Weight.thin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thin"))]
    pub fn thin(platform: Platform) -> UiFontWeight {
        platform.never()
    }

    /// `UIKit.UIFont.Weight.light`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "light"))]
    pub fn light(platform: Platform) -> UiFontWeight {
        platform.never()
    }

    /// `UIKit.UIFont.Weight.regular`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "regular"))]
    pub fn regular(platform: Platform) -> UiFontWeight {
        platform.never()
    }

    /// `UIKit.UIFont.Weight.medium`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "medium"))]
    pub fn medium(platform: Platform) -> UiFontWeight {
        platform.never()
    }

    /// `UIKit.UIFont.Weight.semibold`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "semibold"))]
    pub fn semibold(platform: Platform) -> UiFontWeight {
        platform.never()
    }

    /// `UIKit.UIFont.Weight.bold`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bold"))]
    pub fn bold(platform: Platform) -> UiFontWeight {
        platform.never()
    }
}

impl UiFontWeight {
    /// `UIKit.UIFont.Weight.heavy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "heavy"))]
    pub fn heavy(platform: Platform) -> UiFontWeight {
        platform.never()
    }

    /// `UIKit.UIFont.Weight.black`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "black"))]
    pub fn black(platform: Platform) -> UiFontWeight {
        platform.never()
    }
}

/// `UIKit.UIFont.Width`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIFont.Width"))]
pub struct UiFontWidth {
    pub(crate) absent: Absent,
}

impl Clone for UiFontWidth {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFontWidth {
    /// `UIKit.UIFont.Width.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: f64) -> UiFontWidth {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFont.Width.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: f64) -> UiFontWidth {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFont.Width.condensed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "condensed"))]
    pub fn condensed(platform: Platform) -> UiFontWidth {
        platform.never()
    }

    /// `UIKit.UIFont.Width.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> UiFontWidth {
        platform.never()
    }

    /// `UIKit.UIFont.Width.expanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "expanded"))]
    pub fn expanded(platform: Platform) -> UiFontWidth {
        platform.never()
    }

    /// `UIKit.UIFont.Width.compressed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "compressed"))]
    pub fn compressed(platform: Platform) -> UiFontWidth {
        platform.never()
    }
}

/// `UIKit.UIForceTouchCapability`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIForceTouchCapability"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiForceTouchCapability(pub isize);

impl UiForceTouchCapability {
    /// `UIKit.UIForceTouchCapability.unknown`.
    pub const UNKNOWN: UiForceTouchCapability = UiForceTouchCapability(0);

    /// `UIKit.UIForceTouchCapability.unavailable`.
    pub const UNAVAILABLE: UiForceTouchCapability = UiForceTouchCapability(1);

    /// `UIKit.UIForceTouchCapability.available`.
    pub const AVAILABLE: UiForceTouchCapability = UiForceTouchCapability(2);
}

/// `UIKit.UIGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGestureRecognizer", main_actor)
)]
pub struct UiGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiGestureRecognizer {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}
