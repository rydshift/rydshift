// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewCell {
    /// `UIKit.UICollectionViewCell.selectedBackgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedBackgroundView"))]
    pub fn selected_background_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCell.selectedBackgroundView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedBackgroundView", set)
    )]
    pub fn set_selected_background_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCell.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiCollectionViewCell {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UICollectionViewCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCollectionViewCell> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICollectionViewCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionViewCell {
        main.never()
    }
}

/// `UIKit.UICollectionViewCell.DragState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UICollectionViewCell.DragState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCollectionViewCellDragState(pub isize);

impl UiCollectionViewCellDragState {
    /// `UIKit.UICollectionViewCell.DragState.none`.
    pub const NONE: UiCollectionViewCellDragState = UiCollectionViewCellDragState(0);

    /// `UIKit.UICollectionViewCell.DragState.lifting`.
    pub const LIFTING: UiCollectionViewCellDragState = UiCollectionViewCellDragState(1);

    /// `UIKit.UICollectionViewCell.DragState.dragging`.
    pub const DRAGGING: UiCollectionViewCellDragState = UiCollectionViewCellDragState(2);
}

/// `UIKit.UICollectionViewCompositionalLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionViewCompositionalLayout", main_actor)
)]
pub struct UiCollectionViewCompositionalLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewCompositionalLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewCompositionalLayout {
    /// The value as a `UIKit.UICollectionViewLayout`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_collection_view_layout(&self) -> UiCollectionViewLayout {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewCompositionalLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewCompositionalLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewCompositionalLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionViewCompositionalLayout {
    /// `UIKit.UICollectionViewCompositionalLayout.list(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "list(using:)"))]
    pub fn list(
        main: MainThread,
        configuration: &UiCollectionLayoutListConfiguration,
    ) -> UiCollectionViewCompositionalLayout {
        let _ = configuration;
        main.never()
    }

    /// `UIKit.UICollectionViewCompositionalLayout.init(section:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(section:)"))]
    pub fn with_section(
        main: MainThread,
        section: &NsCollectionLayoutSection,
    ) -> UiCollectionViewCompositionalLayout {
        let _ = section;
        main.never()
    }

    /// `UIKit.UICollectionViewCompositionalLayout.init(section:configuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(section:configuration:)"))]
    pub fn with_section_configuration(
        main: MainThread,
        section: &NsCollectionLayoutSection,
        configuration: &UiCollectionViewCompositionalLayoutConfiguration,
    ) -> UiCollectionViewCompositionalLayout {
        let _ = (section, configuration);
        main.never()
    }

    /// `UIKit.UICollectionViewCompositionalLayout.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> UiCollectionViewCompositionalLayoutConfiguration {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCompositionalLayout.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration", set))]
    pub fn set_configuration(&self, value: &UiCollectionViewCompositionalLayoutConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCompositionalLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<UiCollectionViewCompositionalLayout> {
        let _ = coder;
        main.never()
    }
}

/// `UIKit.UICollectionViewCompositionalLayoutConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UICollectionViewCompositionalLayoutConfiguration",
        main_actor
    )
)]
pub struct UiCollectionViewCompositionalLayoutConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionViewCompositionalLayoutConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionViewCompositionalLayoutConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICollectionViewCompositionalLayoutConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionViewCompositionalLayoutConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionViewCompositionalLayoutConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}
