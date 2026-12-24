//! The project's egui surfaces. Each is a crate named `egui-<name>`.

use spodeian_site::manifest::{EguiSurface, Mount};

/// The surfaces the build compiles and checks.
// Skipped: rustfmt would want a different shape for each choice.
#[rustfmt::skip]
pub const SURFACES: &[EguiSurface] = &[
{%- if egui_surfaces != "embedded" %}
    EguiSurface {
        name: "app",
        mount: Mount::Page("/app/"),
        fallback: "The app needs JavaScript and WebAssembly.",
    },
{%- endif %}
{%- if egui_surfaces != "app" %}
    EguiSurface {
        name: "example",
        mount: Mount::Embedded,
        fallback: "This interactive example needs JavaScript and WebAssembly.",
    },
{%- endif %}
];

/// The footer's link groups, with a link to any surface that has a page of its own.
#[rustfmt::skip]
macro_rules! footer {
    ($group:expr) => {
        &[
            $group,
{%- if egui_surfaces != "embedded" %}
            LinkGroup {
                title: "App",
                links: &[Link {
                    label: "Open the app",
                    href: "/app/",
                }],
            },
{%- endif %}
        ]
    };
}
pub(crate) use footer;
