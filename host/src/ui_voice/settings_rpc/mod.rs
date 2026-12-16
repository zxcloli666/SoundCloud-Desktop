mod activation;
mod audio;
mod llm;

use sc_app::Builder;

pub(crate) use self::activation::{
    clear_hotkey, clear_hotkey_problem, download_missing, record_hotkey, set_headset_enabled,
    set_headset_gesture, turn_on,
};
pub(crate) use self::audio::{rescan_devices, set_speak_mode, toggle_mic_device, toggle_preview};
pub(crate) use self::llm::{
    clear_api_key, list_models, save_endpoint, select_qwen, set_llm_source, set_mode, test_endpoint,
};

pub(crate) fn register_settings_methods(app: &mut Builder) {
    app.method("ui.voice_turn_on", turn_on)
        .method("ui.voice_download_missing", download_missing)
        .method("ui.voice_set_mode", set_mode)
        .method("ui.voice_set_llm_source", set_llm_source)
        .method("ui.voice_select_qwen", select_qwen)
        .method("ui.voice_save_endpoint", save_endpoint)
        .method("ui.voice_clear_api_key", clear_api_key)
        .method("ui.voice_test_endpoint", test_endpoint)
        .method("ui.voice_list_models", list_models)
        .method("ui.voice_record_hotkey", record_hotkey)
        .method("ui.voice_clear_hotkey", clear_hotkey)
        .method("ui.voice_clear_hotkey_problem", clear_hotkey_problem)
        .method("ui.voice_set_headset_enabled", set_headset_enabled)
        .method("ui.voice_set_headset_gesture", set_headset_gesture)
        .method("ui.voice_toggle_mic_device", toggle_mic_device)
        .method("ui.voice_rescan_devices", rescan_devices)
        .method("ui.voice_set_speak_mode", set_speak_mode)
        .method("ui.voice_toggle_preview", toggle_preview);
}
