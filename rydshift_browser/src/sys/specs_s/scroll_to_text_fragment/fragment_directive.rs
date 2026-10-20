// What `scroll-to-text-fragment` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `FragmentDirective`: [MDN](https://developer.mozilla.org/docs/Web/API/FragmentDirective).
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FragmentDirective`).
#[cfg_attr(rydshift, rydshift::host(interface = "FragmentDirective"))]
pub struct FragmentDirective {
    pub(in crate::sys) absent: Absent,
}

impl Clone for FragmentDirective {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for FragmentDirective {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for FragmentDirective {}

impl Handle for FragmentDirective {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for FragmentDirective {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "FragmentDirective"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl Document {
    /// `Document.fragmentDirective`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.fragmentDirective`).
    #[cfg_attr(rydshift, rydshift::host(getter = "fragmentDirective"))]
    pub fn fragment_directive(
        &self,
        feature: crate::features::DocumentFragmentDirective,
    ) -> FragmentDirective {
        let _ = feature;
        match self.absent {}
    }
}
