use serde_json::{Value, json};

pub fn core() -> Vec<(&'static str, Value)> {
    vec![
        ("language", json!("ru")),
        ("appIcon", json!("mono")),
        ("normalizeVolume", json!(false)),
        ("skipSilence", json!(true)),
        ("crossfadeSec", json!(7)),
        ("crossfadeCurve", json!("linear")),
        ("autoplay", json!(false)),
        ("skipStuckAfterSec", json!(30)),
        ("searchPlayback", json!("similar")),
        ("hoverPreviewDuringPlayback", json!(true)),
        ("lyricsHighlight", json!("line")),
        ("lyricsVisualizer", json!(true)),
        ("showErrorToasts", json!(false)),
        ("sendErrorReports", json!(false)),
        ("blockedKeywords", json!(["nightcore", "slowed"])),
        ("audioCacheLimitMB", json!(-1)),
    ]
}

pub fn desktop() -> Vec<(&'static str, Value)> {
    vec![
        ("startupPage", json!("search")),
        ("closeAction", json!("quit")),
        ("globalHotkeysEnabled", json!(true)),
        ("scheme", json!("white")),
        ("themePreset", json!("forest")),
        ("accentColor", json!("#22c55e")),
        ("bgPrimary", json!("#050e08")),
        ("interfaceFont", json!("manrope")),
        ("coverTint", json!(true)),
        ("coverAccent", json!(true)),
        ("miniPlayerSolid", json!(true)),
        ("perfMode", json!("light")),
        ("perfModeUserSet", json!(true)),
        ("uiScale", json!(120)),
        ("sidebarCollapsed", json!(true)),
        ("customCssEnabled", json!(false)),
        (
            "customCss",
            json!(":root { --color-accent: #8b5cf6 !important; }"),
        ),
        ("discordRpcEnabled", json!(false)),
    ]
}
