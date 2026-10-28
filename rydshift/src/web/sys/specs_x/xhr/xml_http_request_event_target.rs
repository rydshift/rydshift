// What `xhr` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `XMLHttpRequestEventTarget`: [MDN](https://developer.mozilla.org/docs/Web/API/XMLHttpRequestEventTarget).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XMLHttpRequestEventTarget"))]
pub struct XmlHttpRequestEventTarget {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for XmlHttpRequestEventTarget {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for XmlHttpRequestEventTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XmlHttpRequestEventTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XmlHttpRequestEventTarget {}

impl Handle for XmlHttpRequestEventTarget {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XmlHttpRequestEventTarget {
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(instance_of = "XMLHttpRequestEventTarget")
    )]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `XMLHttpRequestUpload`: [MDN](https://developer.mozilla.org/docs/Web/API/XMLHttpRequestUpload).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XMLHttpRequestUpload"))]
pub struct XmlHttpRequestUpload {
    pub(in crate::web::sys) parent: XmlHttpRequestEventTarget,
}

impl std::ops::Deref for XmlHttpRequestUpload {
    type Target = XmlHttpRequestEventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XmlHttpRequestEventTarget {
        &self.parent
    }
}

impl Clone for XmlHttpRequestUpload {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XmlHttpRequestUpload {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XmlHttpRequestUpload {}

impl Handle for XmlHttpRequestUpload {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XmlHttpRequestUpload {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XMLHttpRequestUpload"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `XMLHttpRequest`: [MDN](https://developer.mozilla.org/docs/Web/API/XMLHttpRequest).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "XMLHttpRequest"))]
pub struct XmlHttpRequest {
    pub(in crate::web::sys) parent: XmlHttpRequestEventTarget,
}

impl std::ops::Deref for XmlHttpRequest {
    type Target = XmlHttpRequestEventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &XmlHttpRequestEventTarget {
        &self.parent
    }
}

impl Clone for XmlHttpRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for XmlHttpRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for XmlHttpRequest {}

impl Handle for XmlHttpRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for XmlHttpRequest {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "XMLHttpRequest"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
