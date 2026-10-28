// What `dom` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Comment {
    /// `new Comment(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Comment", throws))]
    pub fn new(scope: &Window) -> Result<Comment, JsError> {
        match scope.absent {}
    }

    /// `new Comment(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "Comment", throws))]
    pub fn new_with_data(scope: &Window, data: &str) -> Result<Comment, JsError> {
        let _ = data;
        match scope.absent {}
    }
}

/// `AbstractRange`: [MDN](https://developer.mozilla.org/docs/Web/API/AbstractRange).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "AbstractRange"))]
pub struct AbstractRange {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AbstractRange {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AbstractRange {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AbstractRange {}

impl Handle for AbstractRange {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for AbstractRange {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "AbstractRange"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl AbstractRange {
    /// `AbstractRange.startContainer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "startContainer"))]
    pub fn start_container(&self) -> Node {
        match self.absent {}
    }

    /// `AbstractRange.startOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "startOffset"))]
    pub fn start_offset(&self) -> u32 {
        match self.absent {}
    }

    /// `AbstractRange.endContainer`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "endContainer"))]
    pub fn end_container(&self) -> Node {
        match self.absent {}
    }

    /// `AbstractRange.endOffset`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "endOffset"))]
    pub fn end_offset(&self) -> u32 {
        match self.absent {}
    }

    /// `AbstractRange.collapsed`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "collapsed"))]
    pub fn collapsed(&self) -> bool {
        match self.absent {}
    }
}

/// `StaticRange`: [MDN](https://developer.mozilla.org/docs/Web/API/StaticRange).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "StaticRange"))]
pub struct StaticRange {
    pub(in crate::web::sys) parent: AbstractRange,
}

impl std::ops::Deref for StaticRange {
    type Target = AbstractRange;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AbstractRange {
        &self.parent
    }
}

impl Clone for StaticRange {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for StaticRange {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for StaticRange {}

impl Handle for StaticRange {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for StaticRange {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "StaticRange"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl StaticRange {
    /// `new StaticRange(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "StaticRange", throws))]
    pub fn new(
        scope: &Window,
        init: &StaticRangeInit,
    ) -> Result<StaticRange, InvalidNodeTypeError> {
        let _ = init;
        match scope.absent {}
    }
}

/// `Range`: [MDN](https://developer.mozilla.org/docs/Web/API/Range).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "Range"))]
pub struct Range {
    pub(in crate::web::sys) parent: AbstractRange,
}

impl std::ops::Deref for Range {
    type Target = AbstractRange;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &AbstractRange {
        &self.parent
    }
}

impl Clone for Range {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for Range {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for Range {}

impl Handle for Range {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for Range {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "Range"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
