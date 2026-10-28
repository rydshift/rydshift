// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSCollectionViewTransitionLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewTransitionLayout", main_actor)
)]
pub struct NsCollectionViewTransitionLayout {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewTransitionLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewTransitionLayout {
    /// The value as a `AppKit.NSCollectionViewLayout`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_collection_view_layout(&self) -> NsCollectionViewLayout {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewTransitionLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewTransitionLayout> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewTransitionLayout) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionViewTransitionLayout {
    /// `AppKit.NSCollectionViewTransitionLayout.transitionProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitionProgress"))]
    pub fn transition_progress(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCollectionViewTransitionLayout.transitionProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitionProgress", set))]
    pub fn set_transition_progress(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewTransitionLayout.currentLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentLayout"))]
    pub fn current_layout(&self) -> NsCollectionViewLayout {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewTransitionLayout.nextLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextLayout"))]
    pub fn next_layout(&self) -> NsCollectionViewLayout {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewTransitionLayout.init(currentLayout:nextLayout:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(currentLayout:nextLayout:)")
    )]
    pub fn with_current_layout_next_layout(
        main: MainThread,
        current_layout: &NsCollectionViewLayout,
        new_layout: &NsCollectionViewLayout,
    ) -> NsCollectionViewTransitionLayout {
        let _ = (current_layout, new_layout);
        main.never()
    }

    /// `AppKit.NSCollectionViewTransitionLayout.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<NsCollectionViewTransitionLayout> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSCollectionViewTransitionLayout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionViewTransitionLayout {
        main.never()
    }
}

/// `AppKit.NSCollectionView.UpdateAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSCollectionView.UpdateAction")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsCollectionViewUpdateAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "insert"))]
    Insert,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "delete"))]
    Delete,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "reload"))]
    Reload,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "move"))]
    Move,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
}

/// `AppKit.NSCollectionViewUpdateItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionViewUpdateItem", main_actor)
)]
pub struct NsCollectionViewUpdateItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionViewUpdateItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionViewUpdateItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionViewUpdateItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionViewUpdateItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionViewUpdateItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCollectionViewUpdateItem {
    /// `AppKit.NSCollectionViewUpdateItem.indexPathBeforeUpdate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPathBeforeUpdate"))]
    pub fn index_path_before_update(&self) -> Option<IndexPath> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewUpdateItem.indexPathAfterUpdate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPathAfterUpdate"))]
    pub fn index_path_after_update(&self) -> Option<IndexPath> {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewUpdateItem.updateAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "updateAction"))]
    pub fn update_action(&self) -> NsCollectionViewUpdateAction {
        match self.absent {}
    }

    /// `AppKit.NSCollectionViewUpdateItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCollectionViewUpdateItem {
        main.never()
    }
}
