//! SigmaOS-are-we-gui-yet — thin CLI entry point.
//!
//! The library lives in `src/lib.rs`; this binary only wires argv/stdout.

use sigmaos_are_we_gui_yet_lib::Component;

fn main() {
    let mut component = Component::new();
    if let Err(e) = component.init().and_then(|_| component.run()) {
        eprintln!("SigmaOS-are-we-gui-yet: {e}");
        std::process::exit(1);
    }
    println!("SigmaOS-are-we-gui-yet: ok");
}
