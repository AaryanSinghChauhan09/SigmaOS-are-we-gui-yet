#![forbid(unsafe_code)]
fn main() {
    let inv = are_we_gui_yet::inventory();
    let present: Vec<_> = inv.iter().filter(|c| c.present).collect();
    println!("{}", are_we_gui_yet::verdict(&inv));
    println!(
        "session={:?} desktop_files={}",
        are_we_gui_yet::session_type(),
        are_we_gui_yet::desktop_file_count()
    );
    println!("--- present ({}) ---", present.len());
    for c in &present {
        println!("{:<14} {:<10} {}", c.name, c.kind, c.detail);
    }
}
