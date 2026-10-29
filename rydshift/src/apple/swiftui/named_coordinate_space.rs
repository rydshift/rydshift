// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.NamedCoordinateSpace`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NamedCoordinateSpace")
)]
pub struct NamedCoordinateSpace {
    pub(crate) absent: Absent,
}

impl Clone for NamedCoordinateSpace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.Namespace`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Namespace"))]
pub struct Namespace {
    pub(crate) absent: Absent,
}

impl Clone for Namespace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Namespace {
    /// `SwiftUI.Namespace.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Namespace {
        platform.never()
    }

    /// `SwiftUI.Namespace.wrappedValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wrappedValue"))]
    pub fn wrapped_value(&self) -> NamespaceId {
        match self.absent {}
    }
}

/// `SwiftUI.Namespace.ID`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Namespace.ID"))]
pub struct NamespaceId {
    pub(crate) absent: Absent,
}

impl Clone for NamespaceId {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NamespaceId {
    /// `SwiftUI.Namespace.ID.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.NavigationBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.NavigationBarItem",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct NavigationBarItem {
    pub(crate) absent: Absent,
}

impl Clone for NavigationBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.NavigationControlGroupStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.NavigationControlGroupStyle")
)]
pub struct NavigationControlGroupStyle {
    pub(crate) absent: Absent,
}

impl Clone for NavigationControlGroupStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NavigationControlGroupStyle {
    /// `SwiftUI.NavigationControlGroupStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NavigationControlGroupStyle {
        platform.never()
    }

    /// `SwiftUI.NavigationControlGroupStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &ControlGroupStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.NavigationLink`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.NavigationLink"))]
pub struct NavigationLink<Label: View, Destination: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
    destination: PhantomData<Destination>,
}

impl<Label: View, Destination: View> Clone for NavigationLink<Label, Destination> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = (self.label, self.destination);
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.NavigationLink` to `SwiftUI.View`.
impl<Label: View, Destination: View> View for NavigationLink<Label, Destination> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label, self.destination);
        main.never::<SomeView>()
    }
}

impl<Label: View, Destination: View> NavigationLink<Label, Destination> {
    /// `SwiftUI.NavigationLink.init(destination:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(destination:label:)",
            builder = "destination",
            builder = "label"
        )
    )]
    pub fn with_destination_label(
        platform: Platform,
        destination: Destination,
        label: Label,
    ) -> NavigationLink<Label, Destination> {
        let _ = (destination, label);
        platform.never()
    }

    /// `SwiftUI.NavigationLink.isDetailLink(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "isDetailLink(_:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn is_detail_link(&self, is_detail_link: bool) -> SomeView {
        let _ = is_detail_link;
        match self.absent {}
    }
}

/// `SwiftUI.NavigationLinkPickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.NavigationLinkPickerStyle",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct NavigationLinkPickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for NavigationLinkPickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NavigationLinkPickerStyle {
    /// `SwiftUI.NavigationLinkPickerStyle.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NavigationLinkPickerStyle {
        platform.never()
    }
}

/// `SwiftUI.NavigationPath`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.NavigationPath"))]
pub struct NavigationPath {
    pub(crate) absent: Absent,
}

impl Clone for NavigationPath {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
