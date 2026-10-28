// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCalendarView {
    /// `UIKit.UICalendarView.availableDateRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availableDateRange"))]
    pub fn available_date_range(&self) -> DateInterval {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.availableDateRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "availableDateRange", set))]
    pub fn set_available_date_range(&self, value: &DateInterval) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.visibleDateComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleDateComponents"))]
    pub fn visible_date_components(&self) -> DateComponents {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.visibleDateComponents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "visibleDateComponents", set)
    )]
    pub fn set_visible_date_components(&self, value: &DateComponents) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.setVisibleDateComponents(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setVisibleDateComponents(_:animated:)")
    )]
    pub fn set_visible_date_components_animated(
        &self,
        date_components: &DateComponents,
        animated: bool,
    ) {
        let _ = (date_components, animated);
        match self.absent {}
    }

    /// `UIKit.UICalendarView.wantsDateDecorations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsDateDecorations"))]
    pub fn wants_date_decorations(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICalendarView.wantsDateDecorations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsDateDecorations", set))]
    pub fn set_wants_date_decorations(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICalendarView.reloadDecorations(forDateComponents:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "reloadDecorations(forDateComponents:animated:)")
    )]
    pub fn reload_decorations(&self, dates: &[&DateComponents], animated: bool) {
        let _ = (dates, animated);
        match self.absent {}
    }

    /// `UIKit.UICalendarView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiCalendarView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UICalendarView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCalendarView> {
        let _ = coder;
        main.never()
    }
}

impl UiCalendarView {
    /// `UIKit.UICalendarView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCalendarView {
        main.never()
    }
}

/// `UIKit.UICalendarView.Decoration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICalendarView.Decoration", main_actor)
)]
pub struct UiCalendarViewDecoration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCalendarViewDecoration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCalendarViewDecoration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICalendarView.Decoration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCalendarViewDecoration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCalendarViewDecoration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
