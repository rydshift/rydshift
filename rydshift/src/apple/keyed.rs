//! Views SwiftUI tells apart by ids Rust gives them, through `RydshiftApple`'s `Keyed`, a
//! `ForEach` of them: a view keeps the state SwiftUI holds of it as views are put before it or
//! taken away.

use std::marker::PhantomData;

use crate::apple::host::{Absent, MainThread, Platform};
use crate::apple::swiftui::{SomeView, View};

/// Views, each told apart by its id.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "RydshiftApple.Keyed"))]
pub struct Keyed<Content: View> {
    absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Keyed<Content> {
    /// The views of `content`, each told apart by the id at its position in `ids`, or `None` where
    /// two share an id or the two are not as many, which SwiftUI could not tell apart.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(ids:content:)"))]
    pub fn new(platform: Platform, ids: &[i64], content: Vec<Content>) -> Option<Keyed<Content>> {
        let _ = (ids, content);
        platform.never()
    }
}

impl<Content: View> Clone for Keyed<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `RydshiftApple.Keyed` to `SwiftUI.View`.
impl<Content: View> View for Keyed<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}
