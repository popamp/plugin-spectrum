//! Spectrum for Popamp: a visual plug-in, and the example of one. It only
//! says what to draw; the player makes every GPU call. The calls are
//! described in [popamp-plugin-api](https://github.com/popamp/popamp-plugin-api),
//! the scene in Popamp's docs/plugins.md.

const COMMON: &str = include_str!("common.wgsl");
const TRAIL: &str = include_str!("trail.wgsl");
const SHOW: &str = concat!(include_str!("common.wgsl"), include_str!("show.wgsl"));

/// How a bar is drawn: the `bars` setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// A solid bar.
    Lines,
    /// A bar cut into rounded squares as wide as the bar.
    Boxes,
}

impl Style {
    /// The setting's value; anything but `Boxes`, or none, is `Lines`.
    pub fn from_setting(value: Option<&str>) -> Style {
        match value {
            Some("Boxes") => Style::Boxes,
            _ => Style::Lines,
        }
    }
}

/// Two passes: the bars go over last frame's picture, moved up and dimmed,
/// and the result is shown in the window. The style is a constant of the
/// shader, so each style is its own scene.
pub fn scene_json(style: Style) -> String {
    let trail = format!("{COMMON}const BOXES = {};\n{TRAIL}", style == Style::Boxes);
    serde_json::json!({
        "targets": [{ "name": "trail" }],
        "passes": [
            { "shader": trail, "target": "trail", "inputs": ["trail"] },
            { "shader": SHOW, "inputs": ["trail"] },
        ],
    })
    .to_string()
}

#[cfg(target_arch = "wasm32")]
mod plugin {
    use extism_pdk::*;
    use popamp_plugin_api::{Version, VERSION};

    #[plugin_fn]
    pub fn api_version(_: String) -> FnResult<Json<Version>> {
        Ok(Json(VERSION))
    }

    #[plugin_fn]
    pub fn scene(_: Vec<u8>) -> FnResult<String> {
        let bars = config::get("bars")?;
        Ok(crate::scene_json(crate::Style::from_setting(bars.as_deref())))
    }
}
