//! The project has no egui surfaces.

use spodeian_site::manifest::EguiSurface;

/// The surfaces the build compiles and checks.
pub const SURFACES: &[EguiSurface] = &[];

/// The footer's link groups, with a link to any surface that has a page of its own.
macro_rules! footer {
    ($group:expr) => {
        &[$group]
    };
}
pub(crate) use footer;
