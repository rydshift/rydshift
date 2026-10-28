// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTreeController {
    /// `AppKit.NSTreeController.removeSelectionIndexPaths(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeSelectionIndexPaths(_:)")
    )]
    pub fn remove_selection_index_paths(&self, index_paths: &[&IndexPath]) -> bool {
        let _ = index_paths;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.selectedNodes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedNodes"))]
    pub fn selected_nodes(&self) -> Vec<NsTreeNode> {
        match self.absent {}
    }

    /// `AppKit.NSTreeController.childrenKeyPath(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "childrenKeyPath(for:)"))]
    pub fn children_key_path_for(&self, node: &NsTreeNode) -> Option<String> {
        let _ = node;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.countKeyPath(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "countKeyPath(for:)"))]
    pub fn count_key_path_for(&self, node: &NsTreeNode) -> Option<String> {
        let _ = node;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.leafKeyPath(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "leafKeyPath(for:)"))]
    pub fn leaf_key_path_for(&self, node: &NsTreeNode) -> Option<String> {
        let _ = node;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.init(content:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(content:)"))]
    pub fn with_content(platform: Platform, content: Option<&NsObject>) -> NsTreeController {
        let _ = content;
        platform.never()
    }

    /// `AppKit.NSTreeController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTreeController> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTreeController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTreeController {
        platform.never()
    }
}

/// `AppKit.NSTreeNode`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTreeNode"))]
pub struct NsTreeNode {
    pub(crate) absent: Absent,
}

impl Clone for NsTreeNode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTreeNode {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTreeNode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTreeNode> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTreeNode) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTreeNode {
    /// `AppKit.NSTreeNode.init(representedObject:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(representedObject:)"))]
    pub fn with_represented_object(
        platform: Platform,
        model_object: Option<&NsObject>,
    ) -> NsTreeNode {
        let _ = model_object;
        platform.never()
    }

    /// `AppKit.NSTreeNode.indexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPath"))]
    pub fn index_path(&self) -> IndexPath {
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.isLeaf`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLeaf"))]
    pub fn is_leaf(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.children`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "children"))]
    pub fn children(&self) -> Option<Vec<NsTreeNode>> {
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.mutableChildren`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mutableChildren"))]
    pub fn mutable_children(&self) -> NsMutableArray {
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.descendant(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "descendant(at:)"))]
    pub fn descendant(&self, index_path: &IndexPath) -> Option<NsTreeNode> {
        let _ = index_path;
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<NsTreeNode> {
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.sort(with:recursively:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sort(with:recursively:)"))]
    pub fn sort(&self, sort_descriptors: &[&NsSortDescriptor], recursively: bool) {
        let _ = (sort_descriptors, recursively);
        match self.absent {}
    }

    /// `AppKit.NSTreeNode.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTreeNode {
        platform.never()
    }
}

/// `AppKit.NSTypesetter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTypesetter"))]
pub struct NsTypesetter {
    pub(crate) absent: Absent,
}

impl Clone for NsTypesetter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTypesetter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTypesetter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTypesetter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTypesetter) -> bool {
        let _ = other;
        match self.absent {}
    }
}
