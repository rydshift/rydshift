// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UICanvasFeedbackGenerator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICanvasFeedbackGenerator", main_actor)
)]
pub struct UiCanvasFeedbackGenerator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCanvasFeedbackGenerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCanvasFeedbackGenerator {
    /// The value as a `UIKit.UIFeedbackGenerator`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_feedback_generator(&self) -> UiFeedbackGenerator {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICanvasFeedbackGenerator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCanvasFeedbackGenerator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCanvasFeedbackGenerator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCanvasFeedbackGenerator {
    /// `UIKit.UICanvasFeedbackGenerator.alignmentOccurred(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignmentOccurred(at:)"))]
    pub fn alignment_occurred(&self, location: CgPoint) {
        let _ = location;
        match self.absent {}
    }

    /// `UIKit.UICanvasFeedbackGenerator.pathCompleted(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pathCompleted(at:)"))]
    pub fn path_completed(&self, location: CgPoint) {
        let _ = location;
        match self.absent {}
    }

    /// `UIKit.UICanvasFeedbackGenerator.init(view:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(view:)"))]
    pub fn with_view(main: MainThread, view: &UiView) -> UiCanvasFeedbackGenerator {
        let _ = view;
        main.never()
    }
}

/// `UIKit.UICellAccessory`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UICellAccessory"))]
pub struct UiCellAccessory {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessory {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCellAccessory {
    /// `UIKit.UICellAccessory.disclosureIndicator(displayed:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "disclosureIndicator(displayed:options:)")
    )]
    pub fn disclosure_indicator(
        platform: Platform,
        displayed: UiCellAccessoryDisplayedState,
        options: &UiCellAccessoryDisclosureIndicatorOptions,
    ) -> UiCellAccessory {
        let _ = (displayed, options);
        platform.never()
    }

    /// `UIKit.UICellAccessory.checkmark(displayed:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "checkmark(displayed:options:)")
    )]
    pub fn checkmark(
        platform: Platform,
        displayed: UiCellAccessoryDisplayedState,
        options: &UiCellAccessoryCheckmarkOptions,
    ) -> UiCellAccessory {
        let _ = (displayed, options);
        platform.never()
    }

    /// `UIKit.UICellAccessory.reorder(displayed:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "reorder(displayed:options:)")
    )]
    pub fn reorder(
        platform: Platform,
        displayed: UiCellAccessoryDisplayedState,
        options: &UiCellAccessoryReorderOptions,
    ) -> UiCellAccessory {
        let _ = (displayed, options);
        platform.never()
    }

    /// `UIKit.UICellAccessory.multiselect(displayed:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "multiselect(displayed:options:)")
    )]
    pub fn multiselect(
        platform: Platform,
        displayed: UiCellAccessoryDisplayedState,
        options: &UiCellAccessoryMultiselectOptions,
    ) -> UiCellAccessory {
        let _ = (displayed, options);
        platform.never()
    }

    /// `UIKit.UICellAccessory.label(text:displayed:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "label(text:displayed:options:)")
    )]
    pub fn label(
        platform: Platform,
        text: &str,
        displayed: UiCellAccessoryDisplayedState,
        options: &UiCellAccessoryLabelOptions,
    ) -> UiCellAccessory {
        let _ = (text, displayed, options);
        platform.never()
    }

    /// `UIKit.UICellAccessory.customView(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "customView(configuration:)")
    )]
    pub fn custom_view(
        platform: Platform,
        configuration: &UiCellAccessoryCustomViewConfiguration,
    ) -> UiCellAccessory {
        let _ = configuration;
        platform.never()
    }
}

/// `UIKit.UICellAccessory.CheckmarkOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellAccessory.CheckmarkOptions")
)]
pub struct UiCellAccessoryCheckmarkOptions {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessoryCheckmarkOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiCellAccessoryCheckmarkOptions {
    /// `UIKit.UICellAccessory.CheckmarkOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.CheckmarkOptions.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICellAccessory.CheckmarkOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UICellAccessory.CheckmarkOptions.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&mut self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UICellAccessory.CustomViewConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UICellAccessory.CustomViewConfiguration")
)]
pub struct UiCellAccessoryCustomViewConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiCellAccessoryCustomViewConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
