//! Which sign stands before a row and on a tab: Classic's signs, by what the name of the setting says.
use crate::panels::brand::canvas::MenuIcon;

/// Of a tab, by the key of its name.
pub(super) fn of_tab(name: &str) -> MenuIcon {
    match name.rsplit('.').next().unwrap_or(name) {
        "quick" => MenuIcon::Bolt,
        "picture" | "quality" => MenuIcon::Eye,
        "lighting" | "shadows" => MenuIcon::Sun,
        "effects" => MenuIcon::Spark,
        "water" => MenuIcon::Wave,
        "frames" => MenuIcon::Gauge,
        "stats" => MenuIcon::Bars,
        "display" => MenuIcon::Monitor,
        "controls" => MenuIcon::Gamepad,
        "memory" | "textures" => MenuIcon::Layers,
        "tools" => MenuIcon::Export,
        "mods" => MenuIcon::Cube,
        "search" => MenuIcon::KeyList,
        _ => MenuIcon::StarGear,
    }
}

/// Of a row, by its key. (The first that fits.)
pub(super) fn of(key: &str) -> MenuIcon {
    const SIGNS: [(MenuIcon, &[&str]); 19] = [
        (MenuIcon::Import, &["import"]),
        (MenuIcon::Export, &["export", "zip"]),
        (MenuIcon::Reset, &["reset"]),
        (MenuIcon::Restart, &["restart", "preload", "clear_shaders"]),
        (MenuIcon::Power, &["quit", "close", "awake"]),
        (MenuIcon::Globe, &["language", "network"]),
        (MenuIcon::FpsBadge, &["fps", "frame_rate", "frame_gen", "fg_", "warp"]),
        (MenuIcon::Gauge, &["reflex", "latency", "perf", "benchmark", "limit", "advis", "optim"]),
        (MenuIcon::Bars, &["panel", "stats", "graph"]),
        (MenuIcon::Fullscreen, &["display", "ultrawide", "aspect", "window", "fov", "bars"]),
        (MenuIcon::Monitor, &["resolution", "hdr", "vsync", "scaling", "supersampl", "screen"]),
        (MenuIcon::Mouse, &["mouse", "sensitivity", "invert", "look"]),
        (MenuIcon::Gamepad, &["pad", "vibration", "trigger", "ds_", "controller", "controls"]),
        (MenuIcon::Keyboard, &["key", "mnk"]),
        (MenuIcon::Spark, &["upscal", "dlss", "fsr", "neural", "ray", "rr", "reflection", "sharp"]),
        (MenuIcon::Sun, &["light", "shadow", "exposure", "gamma", "colour", "color", "bright", "lt_", "rt_"]),
        (MenuIcon::Layers, &["texture", "memory", "ram", "cache", "heap", "budget", "vram"]),
        (MenuIcon::Wave, &["blur", "water", "rain", "fog", "audio", "sound"]),
        (MenuIcon::Cube, &["detail", "crowd", "distance", "density", "model", "console"]),
    ];
    SIGNS.iter().find(|(_, words)| words.iter().any(|word| key.contains(word))).map_or(MenuIcon::StarGear, |&(icon, _)| icon)
}
