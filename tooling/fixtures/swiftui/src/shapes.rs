//! A protocol of SwiftUI's that is no actor's, which a type of the crate's and one of the platform's
//! conform to: generic code calls its requirements of either, as a function's value too, and a
//! requirement the crate's impl leaves to Rust's default is SwiftUI's own of the platform's type.

use rydshift::apple::core_graphics::{CgPoint, CgRect, CgSize};
use rydshift::apple::host::Platform;
use rydshift::apple::swiftui::{Path, ProposedViewSize, Rectangle};

#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.Shape"))]
trait Outline: Sized {
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "path(in:)"))]
    fn outline(&self, rect: CgRect) -> Path;

    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "sizeThatFits(_:)"))]
    fn fitting(&self, proposal: ProposedViewSize) -> CgSize {
        let _ = proposal;
        CgSize {
            width: 1.0,
            height: 2.0,
        }
    }
}

impl Outline for Rectangle {
    fn outline(&self, rect: CgRect) -> Path {
        self.path(rect)
    }
}

/// A rectangle inside its own, by as much on each side.
struct Inset {
    platform: Platform,
    by: f64,
}

impl Outline for Inset {
    fn outline(&self, rect: CgRect) -> Path {
        Path::new_cg_rect(
            self.platform,
            CgRect {
                origin: CgPoint {
                    x: rect.origin.x + self.by,
                    y: rect.origin.y + self.by,
                },
                size: CgSize {
                    width: rect.size.width - 2.0 * self.by,
                    height: rect.size.height - 2.0 * self.by,
                },
            },
        )
    }
}

fn rect() -> CgRect {
    CgRect {
        origin: CgPoint { x: 1.0, y: 2.0 },
        size: CgSize {
            width: 10.0,
            height: 20.0,
        },
    }
}

fn measured<O: Outline>(outline: &O) -> Path {
    outline.outline(rect())
}

fn measuring<O: Outline>() -> fn(&O, CgRect) -> Path {
    O::outline
}

fn fitted<O: Outline>(platform: Platform, outline: &O) -> CgSize {
    outline.fitting(ProposedViewSize::new(
        platform,
        CgSize {
            width: 30.0,
            height: 40.0,
        },
    ))
}

fn show(name: &str, path: &Path) {
    let bounds = path.bounding_rect();
    println!(
        "{name}: {} {} {} {}",
        bounds.origin.x, bounds.origin.y, bounds.size.width, bounds.size.height
    );
}

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let rectangle = Rectangle::new(platform);
    let inset = Inset { platform, by: 1.0 };
    show("rectangle", &measured(&rectangle));
    show("inset", &measured(&inset));
    show("rectangle itself", &rectangle.outline(rect()));
    show("inset itself", &inset.outline(rect()));
    show("rectangle's", &measuring::<Rectangle>()(&rectangle, rect()));
    show("inset's", &measuring::<Inset>()(&inset, rect()));
    let fitted_rectangle = fitted(platform, &rectangle);
    let fitted_inset = fitted(platform, &inset);
    println!(
        "fitted: {} {}, {} {}",
        fitted_rectangle.width, fitted_rectangle.height, fitted_inset.width, fitted_inset.height
    );
}
