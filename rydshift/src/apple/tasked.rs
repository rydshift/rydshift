//! A view that runs a Rust future while it is shown, through `RydshiftApple`'s `Tasked`: SwiftUI's
//! `task`, which starts the future as the view appears, and cancels it as the view goes, which
//! drops it.

use std::future::Future;
use std::marker::PhantomData;

use crate::apple::host::{Absent, MainThread};
use crate::apple::swiftui::{SomeView, View};

/// `content`, running a future while it is shown.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "RydshiftApple.Tasked"))]
pub struct Tasked<Content: View> {
    absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Tasked<Content> {
    /// `content`, which runs the future `action` makes each time it appears, until the future is
    /// ready or the view goes.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:_:)", main_actor, callback = "main")
    )]
    pub fn new<F: Future<Output = ()> + 'static>(
        main: MainThread,
        content: Content,
        action: Box<dyn FnMut() -> F>,
    ) -> Tasked<Content> {
        let _ = (content, action);
        main.never()
    }
}

impl<Content: View> Clone for Tasked<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `RydshiftApple.Tasked` to `SwiftUI.View`.
impl<Content: View> View for Tasked<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}
