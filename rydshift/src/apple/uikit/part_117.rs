// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionViewCell {
    /// Sets `UIKit.UICollectionViewCell.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected", set))]
    pub fn set_is_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCell.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCell.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCell.dragStateDidChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dragStateDidChange(_:)"))]
    pub fn drag_state_did_change(&self, drag_state: UiCollectionViewCellDragState) {
        let _ = drag_state;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCell.automaticallyUpdatesBackgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesBackgroundConfiguration")
    )]
    pub fn automatically_updates_background_configuration(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCell.automaticallyUpdatesBackgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesBackgroundConfiguration", set)
    )]
    pub fn set_automatically_updates_background_configuration(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionViewCell.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView"))]
    pub fn background_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionViewCell.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView", set))]
    pub fn set_background_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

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
}

impl UiCollectionViewCell {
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
