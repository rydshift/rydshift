// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCollectionReusableView {
    /// `UIKit.UICollectionReusableView.reuseIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reuseIdentifier"))]
    pub fn reuse_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UICollectionReusableView.prepareForReuse()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareForReuse()"))]
    pub fn prepare_for_reuse(&self) {
        match self.absent {}
    }

    /// `UIKit.UICollectionReusableView.apply(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "apply(_:)"))]
    pub fn apply(&self, layout_attributes: &UiCollectionViewLayoutAttributes) {
        let _ = layout_attributes;
        match self.absent {}
    }

    /// `UIKit.UICollectionReusableView.willTransition(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willTransition(from:to:)"))]
    pub fn will_transition(
        &self,
        old_layout: &UiCollectionViewLayout,
        new_layout: &UiCollectionViewLayout,
    ) {
        let _ = (old_layout, new_layout);
        match self.absent {}
    }

    /// `UIKit.UICollectionReusableView.didTransition(from:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didTransition(from:to:)"))]
    pub fn did_transition(
        &self,
        old_layout: &UiCollectionViewLayout,
        new_layout: &UiCollectionViewLayout,
    ) {
        let _ = (old_layout, new_layout);
        match self.absent {}
    }

    /// `UIKit.UICollectionReusableView.preferredLayoutAttributesFitting(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "preferredLayoutAttributesFitting(_:)")
    )]
    pub fn preferred_layout_attributes_fitting(
        &self,
        layout_attributes: &UiCollectionViewLayoutAttributes,
    ) -> UiCollectionViewLayoutAttributes {
        let _ = layout_attributes;
        match self.absent {}
    }

    /// `UIKit.UICollectionReusableView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiCollectionReusableView {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UICollectionReusableView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCollectionReusableView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICollectionReusableView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCollectionReusableView {
        main.never()
    }
}

/// `UIKit.UICollectionView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICollectionView", main_actor)
)]
pub struct UiCollectionView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCollectionView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCollectionView {
    /// The value as a `UIKit.UIScrollView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_scroll_view(&self) -> UiScrollView {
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

    /// The value, where `object` is a `UIKit.UICollectionView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCollectionView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCollectionView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiCollectionView {
    /// `UIKit.UICollectionView.init(frame:collectionViewLayout:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(frame:collectionViewLayout:)")
    )]
    pub fn with_frame_collection_view_layout(
        main: MainThread,
        frame: CgRect,
        layout: &UiCollectionViewLayout,
    ) -> UiCollectionView {
        let _ = (frame, layout);
        main.never()
    }

    /// `UIKit.UICollectionView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCollectionView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICollectionView.collectionViewLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionViewLayout"))]
    pub fn collection_view_layout(&self) -> UiCollectionViewLayout {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.collectionViewLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collectionViewLayout", set))]
    pub fn set_collection_view_layout(&self, value: &UiCollectionViewLayout) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiCollectionViewDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiCollectionViewDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource"))]
    pub fn data_source(&self) -> Option<AnyUiCollectionViewDataSource> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource", set))]
    pub fn set_data_source(&self, value: Option<&AnyUiCollectionViewDataSource>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UICollectionView.prefetchDataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefetchDataSource"))]
    pub fn prefetch_data_source(&self) -> Option<AnyUiCollectionViewDataSourcePrefetching> {
        match self.absent {}
    }

    /// Sets `UIKit.UICollectionView.prefetchDataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefetchDataSource", set))]
    pub fn set_prefetch_data_source(
        &self,
        value: Option<&AnyUiCollectionViewDataSourcePrefetching>,
    ) {
        let _ = value;
        match self.absent {}
    }
}
