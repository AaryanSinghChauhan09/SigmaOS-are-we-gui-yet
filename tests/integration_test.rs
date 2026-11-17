//! Integration tests for SigmaOS-are-we-gui-yet.

use sigmaos_are_we_gui_yet_lib::Component;

#[test]
fn component_initialises_and_runs() {
    let mut c = Component::new();
    c.init().expect("init should succeed");
    c.run().expect("run should succeed after init");
}
