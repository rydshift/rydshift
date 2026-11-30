//! Generic code over views, by how it holds the one it is handed.

use rydshift::apple::either::Either;
use rydshift::apple::host::{MainThread, Platform};
use rydshift::apple::keyed::Keyed;
use rydshift::apple::swiftui::{HorizontalAlignment, VStack, View};

/// Views one above another.
pub fn column<Content: View>(platform: Platform, content: Content) -> VStack<Content> {
    VStack::with_alignment_spacing_content(
        platform,
        &HorizontalAlignment::center(platform),
        Some(4.0),
        content,
    )
}

/// The view with room around it.
pub fn framed<V: View>(platform: Platform, view: V) -> impl View {
    view.padding_f64(platform, 1.0)
}

/// The view as it was handed.
pub fn same<V: View>(view: V) -> V {
    view
}

/// A view of the one lent.
pub fn lent<V: View + Clone>(platform: Platform, view: &V) -> impl View + use<V> {
    view.clone().padding_f64(platform, 1.0)
}

/// What the view's body is, of a view it lends to.
pub fn asked<V: View>(platform: Platform, main: MainThread, view: &V) -> impl View + use<V> {
    view.body(main).padding_f64(platform, 1.0)
}

/// The first of the views.
pub fn first_of<V: View>(views: Vec<V>) -> Option<V> {
    views.into_iter().next()
}

/// The view the closure makes.
pub fn made<V: View>(make: impl Fn() -> V) -> V {
    make()
}

/// One of the two, dropping the other.
pub fn chosen<V: View>(first: V, second: V, takes_first: bool) -> V {
    if takes_first { first } else { second }
}

/// The views, each told apart by its position.
pub fn keyed<V: View>(platform: Platform, views: Vec<V>) -> Option<Keyed<V>> {
    let ids: Vec<i64> = (0_i64..).zip(&views).map(|(id, _)| id).collect();
    Keyed::new(platform, &ids, views)
}

/// Either of two views.
pub fn either<First: View, Second: View>(
    platform: Platform,
    first: First,
    second: Second,
    takes_first: bool,
) -> Either<First, Second> {
    if takes_first {
        Either::first(platform, first)
    } else {
        Either::second(platform, second)
    }
}

/// A struct of the crate's that holds a view, and gives it back.
pub struct Keeping<V> {
    kept: V,
}

impl<V: View> Keeping<V> {
    pub fn new(kept: V) -> Keeping<V> {
        Keeping { kept }
    }

    pub fn taken(self) -> V {
        self.kept
    }
}
