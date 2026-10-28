// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiLayoutGuide {
    /// `UIKit.UILayoutGuide.rightAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightAnchor"))]
    pub fn right_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.topAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topAnchor"))]
    pub fn top_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.bottomAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomAnchor"))]
    pub fn bottom_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.widthAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthAnchor"))]
    pub fn width_anchor(&self) -> NsLayoutDimension {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.heightAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightAnchor"))]
    pub fn height_anchor(&self) -> NsLayoutDimension {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.centerXAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerXAnchor"))]
    pub fn center_x_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.centerYAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerYAnchor"))]
    pub fn center_y_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `UIKit.UILayoutGuide.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiLayoutGuide> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UILayoutGuide.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiLayoutGuide {
        main.never()
    }

    /// `UIKit.UILayoutGuide.frame(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frame(in:)"))]
    pub fn frame(&self, reference_view: &UiView) -> Option<CgRect> {
        let _ = reference_view;
        match self.absent {}
    }
}

impl UiLayoutGuide {
    /// `UIKit.UILayoutGuide.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `any UIKit.UILayoutGuideAspectFitting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UILayoutGuideAspectFitting")
)]
pub struct AnyUiLayoutGuideAspectFitting {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiLayoutGuideAspectFitting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiLayoutGuideAspectFitting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiLayoutGuideAspectFitting) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UILayoutPriority`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UILayoutPriority"))]
pub struct UiLayoutPriority {
    pub(crate) absent: Absent,
}

impl Clone for UiLayoutPriority {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiLayoutPriority {
    /// `UIKit.UILayoutPriority.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: f32) -> UiLayoutPriority {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UILayoutPriority.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: f32) -> UiLayoutPriority {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UILayoutPriority.required`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "required"))]
    pub fn required(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }

    /// `UIKit.UILayoutPriority.defaultHigh`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultHigh"))]
    pub fn default_high(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }

    /// `UIKit.UILayoutPriority.dragThatCanResizeScene`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "dragThatCanResizeScene")
    )]
    pub fn drag_that_can_resize_scene(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }

    /// `UIKit.UILayoutPriority.sceneSizeStayPut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sceneSizeStayPut"))]
    pub fn scene_size_stay_put(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }

    /// `UIKit.UILayoutPriority.dragThatCannotResizeScene`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "dragThatCannotResizeScene")
    )]
    pub fn drag_that_cannot_resize_scene(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }

    /// `UIKit.UILayoutPriority.defaultLow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultLow"))]
    pub fn default_low(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }

    /// `UIKit.UILayoutPriority.fittingSizeLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fittingSizeLevel"))]
    pub fn fitting_size_level(platform: Platform) -> UiLayoutPriority {
        platform.never()
    }
}

/// `any UIKit.UILayoutSupport`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UILayoutSupport", main_actor)
)]
pub struct AnyUiLayoutSupport {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiLayoutSupport {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiLayoutSupport {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiLayoutSupport) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UILegibilityWeight`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UILegibilityWeight"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiLegibilityWeight(pub isize);

impl UiLegibilityWeight {
    /// `UIKit.UILegibilityWeight.unspecified`.
    pub const UNSPECIFIED: UiLegibilityWeight = UiLegibilityWeight(-1);

    /// `UIKit.UILegibilityWeight.regular`.
    pub const REGULAR: UiLegibilityWeight = UiLegibilityWeight(0);

    /// `UIKit.UILegibilityWeight.bold`.
    pub const BOLD: UiLegibilityWeight = UiLegibilityWeight(1);
}
