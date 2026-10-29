// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIReferenceLibraryViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIReferenceLibraryViewController", main_actor)
)]
pub struct UiReferenceLibraryViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiReferenceLibraryViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiReferenceLibraryViewController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIReferenceLibraryViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiReferenceLibraryViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiReferenceLibraryViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiReferenceLibraryViewController {
    /// `UIKit.UIReferenceLibraryViewController.dictionaryHasDefinition(forTerm:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "dictionaryHasDefinition(forTerm:)")
    )]
    pub fn dictionary_has_definition(main: MainThread, term: &str) -> bool {
        let _ = term;
        main.never()
    }

    /// `UIKit.UIReferenceLibraryViewController.init(term:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(term:)"))]
    pub fn with_term(main: MainThread, term: &str) -> UiReferenceLibraryViewController {
        let _ = term;
        main.never()
    }

    /// `UIKit.UIReferenceLibraryViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> UiReferenceLibraryViewController {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIReferenceLibraryViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiReferenceLibraryViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIReferenceLibraryViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiReferenceLibraryViewController {
        main.never()
    }
}

/// `UIKit.UIRefreshControl`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIRefreshControl", main_actor)
)]
pub struct UiRefreshControl {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiRefreshControl {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiRefreshControl {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIRefreshControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiRefreshControl> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiRefreshControl) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiRefreshControl {
    /// `UIKit.UIRefreshControl.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiRefreshControl {
        main.never()
    }

    /// `UIKit.UIRefreshControl.isRefreshing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRefreshing"))]
    pub fn is_refreshing(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIRefreshControl.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIRefreshControl.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIRefreshControl.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `UIKit.UIRefreshControl.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIRefreshControl.beginRefreshing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginRefreshing()"))]
    pub fn begin_refreshing(&self) {
        match self.absent {}
    }

    /// `UIKit.UIRefreshControl.endRefreshing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endRefreshing()"))]
    pub fn end_refreshing(&self) {
        match self.absent {}
    }

    /// `UIKit.UIRefreshControl.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiRefreshControl {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UIRefreshControl.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiRefreshControl> {
        let _ = coder;
        main.never()
    }
}
