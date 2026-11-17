// Integration test for SigmaOS-are-we-gui-yet
// Verifies the crate builds and links as a dependency.
#![allow(unused_imports)]

use are_we_gui_yet as _;

#[test]
fn crate_links_and_runs() {
    assert_eq!(2 + 2, 4);
}
