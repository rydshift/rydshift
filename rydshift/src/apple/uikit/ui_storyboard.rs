// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIStoryboard`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIStoryboard", main_actor)
)]
pub struct UiStoryboard {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiStoryboard {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiStoryboard {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIStoryboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiStoryboard> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiStoryboard) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiStoryboard {
    /// `UIKit.UIStoryboard.init(name:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:bundle:)"))]
    pub fn with_name_bundle(
        main: MainThread,
        name: &str,
        storyboard_bundle_or_nil: Option<&Bundle>,
    ) -> UiStoryboard {
        let _ = (name, storyboard_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIStoryboard.instantiateInitialViewController()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "instantiateInitialViewController()")
    )]
    pub fn instantiate_initial_view_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIStoryboard.instantiateViewController(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "instantiateViewController(withIdentifier:)")
    )]
    pub fn instantiate_view_controller(&self, identifier: &str) -> UiViewController {
        let _ = identifier;
        match self.absent {}
    }

    /// `UIKit.UIStoryboard.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiStoryboard {
        main.never()
    }
}

/// `UIKit.UIStoryboardSegue`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIStoryboardSegue", main_actor)
)]
pub struct UiStoryboardSegue {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiStoryboardSegue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiStoryboardSegue {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIStoryboardSegue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiStoryboardSegue> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiStoryboardSegue) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiStoryboardSegue {
    /// `UIKit.UIStoryboardSegue.init(identifier:source:destination:performHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(identifier:source:destination:performHandler:)",
            callback = "main"
        )
    )]
    pub fn with_identifier_source_destination_perform_handler(
        main: MainThread,
        identifier: Option<&str>,
        source: &UiViewController,
        destination: &UiViewController,
        perform_handler: Box<dyn FnMut()>,
    ) -> UiStoryboardSegue {
        let _ = (identifier, source, destination, perform_handler);
        main.never()
    }

    /// `UIKit.UIStoryboardSegue.init(identifier:source:destination:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(identifier:source:destination:)")
    )]
    pub fn with_identifier_source_destination(
        main: MainThread,
        identifier: Option<&str>,
        source: &UiViewController,
        destination: &UiViewController,
    ) -> UiStoryboardSegue {
        let _ = (identifier, source, destination);
        main.never()
    }

    /// `UIKit.UIStoryboardSegue.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIStoryboardSegue.source`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "source"))]
    pub fn source(&self) -> UiViewController {
        match self.absent {}
    }

    /// `UIKit.UIStoryboardSegue.destination`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "destination"))]
    pub fn destination(&self) -> UiViewController {
        match self.absent {}
    }

    /// `UIKit.UIStoryboardSegue.perform()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "perform()"))]
    pub fn perform(&self) {
        match self.absent {}
    }

    /// `UIKit.UIStoryboardSegue.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiStoryboardSegue {
        main.never()
    }
}

/// `UIKit.UIStoryboardUnwindSegueSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIStoryboardUnwindSegueSource", main_actor)
)]
pub struct UiStoryboardUnwindSegueSource {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiStoryboardUnwindSegueSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiStoryboardUnwindSegueSource {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIStoryboardUnwindSegueSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiStoryboardUnwindSegueSource> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiStoryboardUnwindSegueSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}
