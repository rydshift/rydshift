// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl SubmitLabel {
    /// `SwiftUI.SubmitLabel.done`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "done"))]
    pub fn done(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.go`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "go"))]
    pub fn go(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.send`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "send"))]
    pub fn send(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.join`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "join"))]
    pub fn join(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.route`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "route"))]
    pub fn route(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.search`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "search"))]
    pub fn search(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.return`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "return"))]
    pub fn return_(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.next`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "next"))]
    pub fn next(platform: Platform) -> SubmitLabel {
        platform.never()
    }

    /// `SwiftUI.SubmitLabel.continue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "continue"))]
    pub fn continue_(platform: Platform) -> SubmitLabel {
        platform.never()
    }
}

/// `SwiftUI.SubmitTriggers`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.SubmitTriggers"))]
pub struct SubmitTriggers {
    pub(crate) absent: Absent,
}

impl Clone for SubmitTriggers {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SubmitTriggers {
    /// `SwiftUI.SubmitTriggers.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.SubmitTriggers.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> SubmitTriggers {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUI.SubmitTriggers.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "text"))]
    pub fn text(platform: Platform) -> SubmitTriggers {
        platform.never()
    }

    /// `SwiftUI.SubmitTriggers.search`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "search"))]
    pub fn search(platform: Platform) -> SubmitTriggers {
        platform.never()
    }
}

/// `SwiftUICore.Subview`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Subview"))]
pub struct Subview {
    pub(crate) absent: Absent,
}

impl Clone for Subview {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Subview {
    /// `SwiftUICore.Subview.id`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "id"))]
    pub fn id(&self) -> SubviewId {
        match self.absent {}
    }

    /// `SwiftUICore.Subview.containerValues`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerValues"))]
    pub fn container_values(&self) -> ContainerValues {
        match self.absent {}
    }
}

/// `SwiftUICore.Subview.ID`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Subview.ID"))]
pub struct SubviewId {
    pub(crate) absent: Absent,
}

impl Clone for SubviewId {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SubviewId {
    /// `SwiftUICore.Subview.ID.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.SubviewsCollection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SubviewsCollection")
)]
pub struct SubviewsCollection {
    pub(crate) absent: Absent,
}

impl Clone for SubviewsCollection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SubviewsCollection {
    /// `SwiftUICore.SubviewsCollection.index(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(before:)"))]
    pub fn index_before(&self, i: isize) -> isize {
        let _ = i;
        match self.absent {}
    }

    /// `SwiftUICore.SubviewsCollection.index(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(after:)"))]
    pub fn index_after(&self, i: isize) -> isize {
        let _ = i;
        match self.absent {}
    }

    /// `SwiftUICore.SubviewsCollection.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> Subview {
        let _ = index;
        match self.absent {}
    }

    /// `SwiftUICore.SubviewsCollection.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.SubviewsCollection.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.SubviewsCollectionSlice`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SubviewsCollectionSlice")
)]
pub struct SubviewsCollectionSlice {
    pub(crate) absent: Absent,
}

impl Clone for SubviewsCollectionSlice {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
