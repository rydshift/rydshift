// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCalendarViewDecoration {
    /// `UIKit.UICalendarView.Decoration.default(color:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "default(color:size:)"))]
    pub fn default(
        main: MainThread,
        color: Option<&UiColor>,
        size: UiCalendarViewDecorationSize,
    ) -> UiCalendarViewDecoration {
        let _ = (color, size);
        main.never()
    }

    /// `UIKit.UICalendarView.Decoration.image(_:color:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "image(_:color:size:)"))]
    pub fn image(
        main: MainThread,
        image: Option<&UiImage>,
        color: Option<&UiColor>,
        size: UiCalendarViewDecorationSize,
    ) -> UiCalendarViewDecoration {
        let _ = (image, color, size);
        main.never()
    }

    /// `UIKit.UICalendarView.Decoration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCalendarViewDecoration {
        main.never()
    }

    /// `UIKit.UICalendarView.Decoration.customView(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "customView(_:)", callback = "main")
    )]
    pub fn custom_view(
        main: MainThread,
        custom_view_provider: Box<dyn FnMut() -> UiView>,
    ) -> UiCalendarViewDecoration {
        let _ = custom_view_provider;
        main.never()
    }
}

/// `UIKit.UICalendarView.DecorationSize`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UICalendarView.DecorationSize")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiCalendarViewDecorationSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
}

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
