#![forbid(unsafe_code)]
//! SigmaOS-are-we-gui-yet — GUI stack inventory.
//!
//! Detects GUI toolkits, display servers, desktop environments,
//! and shell components via pkg-config, binaries, and session
//! state — answering "is there a GUI yet?" for installers and
//! minimal systems.

/// A detected GUI component.
#[derive(Debug, Clone)]
pub struct GuiComponent {
    pub name: String,
    pub kind: &'static str, // toolkit|display|desktop|shell|app
    pub detail: String,
    pub present: bool,
}

/// Known GUI components to probe.
/// (name, kind, pkg-config name, ldconfig library substring)
pub const PROBES: &[(&str, &str, &str, &str)] = &[
    ("gtk4", "toolkit", "gtk4", "libgtk-4"),
    ("gtk3", "toolkit", "gtk+-3.0", "libgtk-3"),
    ("gtk2", "toolkit", "gtk+-2.0", "libgtk-x11-2.0"),
    ("qt6", "toolkit", "Qt6Core", "libQt6Core"),
    ("qt5", "toolkit", "Qt5Core", "libQt5Core"),
    ("sdl3", "toolkit", "sdl3", "libsdl3"),
    ("sdl2", "toolkit", "SDL2", "libsdl2"),
    ("wlroots", "toolkit", "wlroots", "libwlroots"),
    ("wayland", "display", "wayland-client", "libwayland-client"),
    ("x11", "display", "x11", "libX11.so"),
    ("libadwaita", "toolkit", "libadwaita-1", "libadwaita-1"),
    ("flutter", "toolkit", "flutter", "libflutter"),
    ("electron", "toolkit", "electron", "electron"),
    ("wxwidgets", "toolkit", "wxWidgets", "libwx_gtk"),
    ("cairo", "toolkit", "cairo", "libcairo.so"),
    ("pango", "toolkit", "pango", "libpango-1.0"),
];

/// Display servers / compositors to check as binaries.
pub const DAEMONS: &[(&str, &str)] = &[
    ("gnome-shell", "desktop"),
    ("kwin_wayland", "desktop"),
    ("kwin_x11", "desktop"),
    ("mutter", "desktop"),
    ("cinnamon", "desktop"),
    ("xfce4-session", "desktop"),
    ("lxqt-session", "desktop"),
    ("labwc", "compositor"),
    ("sway", "compositor"),
    ("Hyprland", "compositor"),
    ("weston", "compositor"),
    ("Xorg", "display"),
    ("Xwayland", "display"),
    ("gdm", "display-manager"),
    ("sddm", "display-manager"),
];

fn which(name: &str) -> Option<String> {
    let paths = std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin".into());
    for d in paths.split(':') {
        let p = std::path::Path::new(d).join(name);
        if p.exists() {
            return Some(p.to_string_lossy().to_string());
        }
    }
    None
}

/// pkg-config probe.
fn pc_probe(name: &str) -> Option<String> {
    let out = std::process::Command::new("pkg-config")
        .args(["--modversion", name])
        .output()
        .ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        None
    }
}

/// ldconfig -p probe: library substring present in cache?
fn ld_probe(sub: &str) -> bool {
    let Ok(out) = std::process::Command::new("ldconfig").args(["-p"]).output() else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    String::from_utf8_lossy(&out.stdout).contains(sub)
}

/// Inventory all probes.
pub fn inventory() -> Vec<GuiComponent> {
    let mut out = Vec::new();
    for (name, kind, pc, lib) in PROBES {
        if let Some(v) = pc_probe(pc) {
            out.push(GuiComponent {
                name: (*name).to_string(),
                kind,
                detail: format!("pkg-config {pc} {v}"),
                present: true,
            });
        } else if ld_probe(lib) {
            out.push(GuiComponent {
                name: (*name).to_string(),
                kind,
                detail: format!("runtime lib {lib}"),
                present: true,
            });
        } else if which(pc).is_some() {
            out.push(GuiComponent {
                name: (*name).to_string(),
                kind,
                detail: format!("binary {}", which(pc).unwrap()),
                present: true,
            });
        } else {
            out.push(GuiComponent {
                name: (*name).to_string(),
                kind,
                detail: "not found".into(),
                present: false,
            });
        }
    }
    for (name, kind) in DAEMONS {
        let present = which(name).is_some();
        out.push(GuiComponent {
            name: name.to_string(),
            kind,
            detail: which(name).unwrap_or_else(|| "not found".into()),
            present,
        });
    }
    out
}

/// Count .desktop files (installed GUI apps).
pub fn desktop_file_count() -> usize {
    let mut n = 0;
    for dir in ["/usr/share/applications", "/usr/local/share/applications"] {
        if let Ok(rd) = std::fs::read_dir(dir) {
            n += rd
                .flatten()
                .filter(|e| e.file_name().to_string_lossy().ends_with(".desktop"))
                .count();
        }
    }
    n
}

/// Session type from env.
pub fn session_type() -> Option<String> {
    std::env::var("XDG_SESSION_TYPE")
        .ok()
        .or_else(|| std::env::var("XDG_CURRENT_DESKTOP").ok())
}

/// Verdict: is a GUI usable?
pub fn verdict(comps: &[GuiComponent]) -> &'static str {
    let has_display = comps.iter().any(|c| c.kind == "display" && c.present);
    let has_toolkit = comps.iter().any(|c| c.kind == "toolkit" && c.present);
    let has_desktop = comps
        .iter()
        .any(|c| (c.kind == "desktop" || c.kind == "compositor") && c.present);
    let apps = desktop_file_count();
    match (has_display, has_toolkit, has_desktop, apps) {
        (true, true, true, a) if a > 10 => "GUI ready",
        (true, true, _, a) if a > 10 => "GUI-capable (no DE detected)",
        (true, _, _, _) => "partial GUI (display only)",
        _ => "no GUI detected",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probes_have_unique_names() {
        let mut names: Vec<&str> = PROBES.iter().map(|p| p.0).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), PROBES.len());
    }

    #[test]
    fn inventory_runs() {
        let inv = inventory();
        assert!(!inv.is_empty());
        // host has gtk/qt — at least one toolkit present
        assert!(inv.iter().any(|c| c.kind == "toolkit" && c.present));
    }

    #[test]
    fn verdict_logic() {
        let mk = |k: &str, p: bool| GuiComponent {
            name: k.into(),
            kind: "toolkit",
            detail: String::new(),
            present: p,
        };
        let _ = mk;
        assert_eq!(verdict(&[]), "no GUI detected");
    }
}
