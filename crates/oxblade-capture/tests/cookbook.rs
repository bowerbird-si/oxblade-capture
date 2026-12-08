//! The templates of `docs/cookbook.md`, rendered and compared with the output the page shows.

#![allow(missing_docs, clippy::unwrap_used, clippy::expect_used)]

use std::{fs, path::Path};

use oxblade::{engine::Environment, loader::FilesystemLoader, value::ValueMap};

/// The views the cookbook includes.
const VIEWS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../conformance/cookbook");

fn render(template: &str) -> String {
    let environment = oxblade_capture::extend(Environment::builder(FilesystemLoader::new(VIEWS)))
        .expect("the directive registers")
        .build();
    environment
        .render_str(template, ValueMap::new())
        .unwrap_or_else(|error| panic!("{error}"))
}

const ROW: &str = concat!(
    "@capture(row, number, item)\n",
    "    <li>{{ number }}. {{ item }}</li>\n",
    "@endcapture\n",
    "<ul>\n",
    "@foreach (item in ['tea', 'coffee'])\n",
    "    {{ row(loop.index, item) }}\n",
    "@endforeach\n",
    "</ul>\n",
);

const BADGE: &str = concat!(
    "@capture(badge, text, kind = 'info')\n",
    "    <span class=\"badge badge-{{ kind }}\">{{ text }}</span>\n",
    "@endcapture\n",
    "{{ badge('New') }}\n",
    "{{ badge('Beta', 'warning') }}\n",
);

const MAP: &str = concat!(
    "@capture(hello, name)\n",
    "    <p>Hello, {{ name }}.</p>\n",
    "@endcapture\n",
    "@capture(bye, name)\n",
    "    <p>Goodbye, {{ name }}.</p>\n",
    "@endcapture\n",
    "@let(partials = { hello: hello, bye: bye })\n",
    "@foreach (name in ['Ada', 'Linus'])\n",
    "    {{ partials['hello'](name) }}{{ partials['bye'](name) }}\n",
    "@endforeach\n",
);

const CARD: &str = concat!(
    "@let(text = 'Captured blocks are values.')\n",
    "@capture(heading)\n",
    "    <h2>{{ text }}</h2>\n",
    "@endcapture\n",
    "@include('card', { heading: heading })\n",
);

#[test]
fn a_row_partial_called_in_a_loop() {
    assert_eq!(
        render(ROW),
        "<ul>\n            \n    <li>0. tea</li>\n\n            \n            \n    <li>1. coffee</li>\n\n            \n</ul>\n"
    );
}

#[test]
fn a_partial_with_a_default() {
    assert_eq!(
        render(BADGE),
        "<span class=\"badge badge-info\">New</span>\n\n            \n        \n    <span class=\"badge badge-warning\">Beta</span>\n\n            \n"
    );
}

#[test]
fn partials_kept_in_a_map() {
    assert_eq!(
        render(MAP),
        "<p>Hello, Ada.</p>\n\n                    \n    <p>Goodbye, Ada.</p>\n\n            \n            \n    <p>Hello, Linus.</p>\n\n                    \n    <p>Goodbye, Linus.</p>\n\n            \n"
    );
}

#[test]
fn a_capture_passed_to_an_included_view() {
    assert_eq!(
        render(CARD),
        "<section>\n        \n    <h2>Captured blocks are values.</h2>\n\n            \n</section>\n"
    );
    assert_eq!(
        fs::read_to_string(Path::new(VIEWS).join("card.blade.html")).unwrap(),
        "<section>\n{{ heading() }}\n</section>\n"
    );
}

#[test]
fn the_cookbook_shows_these_templates() {
    let docs =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/cookbook.md"))
            .unwrap();
    for template in [ROW, BADGE, MAP, CARD] {
        assert!(docs.contains(template), "docs/cookbook.md lacks {template:?}");
    }
}
