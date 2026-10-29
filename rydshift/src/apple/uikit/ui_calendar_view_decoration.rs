// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    rydshift_tool::apple(raw = "UIKit.UICalendarView.DecorationSize")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCalendarViewDecorationSize(pub isize);

impl UiCalendarViewDecorationSize {
    /// `UIKit.UICalendarView.DecorationSize.small`.
    pub const SMALL: UiCalendarViewDecorationSize = UiCalendarViewDecorationSize(0);

    /// `UIKit.UICalendarView.DecorationSize.medium`.
    pub const MEDIUM: UiCalendarViewDecorationSize = UiCalendarViewDecorationSize(1);

    /// `UIKit.UICalendarView.DecorationSize.large`.
    pub const LARGE: UiCalendarViewDecorationSize = UiCalendarViewDecorationSize(2);
}

/// `any UIKit.UICalendarViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UICalendarViewDelegate", main_actor)
)]
pub struct AnyUiCalendarViewDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiCalendarViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiCalendarViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiCalendarViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiCalendarViewDelegate {
    /// An object that conforms to `UIKit.UICalendarViewDelegate` by `value`'s impl of `UiCalendarViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiCalendarViewDelegate>(main: MainThread, value: T) -> AnyUiCalendarViewDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UICalendarViewDelegate`, which a type conforms to through an adapter: `AnyUiCalendarViewDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UICalendarViewDelegate")
)]
pub trait UiCalendarViewDelegate: Sized + 'static {
    /// `UIKit.UICalendarViewDelegate.calendarView(_:decorationFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "calendarView(_:decorationFor:)")
    )]
    fn calendar_view_decoration_for(
        &self,
        main: MainThread,
        calendar_view: UiCalendarView,
        date_components: DateComponents,
    ) -> Option<UiCalendarViewDecoration> {
        let _ = (calendar_view, date_components);
        main.never()
    }

    /// `UIKit.UICalendarViewDelegate.calendarView(_:didChangeVisibleDateComponentsFrom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "calendarView(_:didChangeVisibleDateComponentsFrom:)")
    )]
    fn calendar_view_did_change_visible_date_components_from(
        &self,
        main: MainThread,
        calendar_view: UiCalendarView,
        previous_date_components: DateComponents,
    ) {
        let _ = (calendar_view, previous_date_components);
        main.never()
    }
}
