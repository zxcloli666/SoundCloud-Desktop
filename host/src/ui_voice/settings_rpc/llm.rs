use sc_app::App;
use sc_rpc::RpcError;
use scd_voice_agent::{
    Voice, VoiceEndpointModelsArgs, VoiceEndpointModelsResult, VoiceEndpointPatch,
    VoiceEndpointTestArgs, VoiceEndpointTestResult, VoiceHandle, VoiceLlmPatch, VoicePatch,
};

use super::super::settings_mode_types::{
    VoiceEndpointSaveArgs, VoiceLlmSourceArgs, VoiceModeArgs, VoiceSelectQwenArgs,
};

pub(crate) async fn set_mode(app: App, args: VoiceModeArgs) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().patch(VoicePatch {
        mode: Some(args.mode),
        ..VoicePatch::default()
    })?;
    Ok(())
}

pub(crate) async fn set_llm_source(app: App, args: VoiceLlmSourceArgs) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().patch(VoicePatch {
        custom_llm: Some(VoiceLlmPatch {
            source: Some(args.source),
            ..VoiceLlmPatch::default()
        }),
        ..VoicePatch::default()
    })?;
    Ok(())
}

pub(crate) async fn select_qwen(app: App, args: VoiceSelectQwenArgs) -> Result<(), RpcError> {
    if !args.id.is_qwen_llm() {
        return Err(RpcError::new(RpcError::BAD_ARGS, "not a qwen llm model"));
    }
    app.state::<VoiceHandle>().patch(VoicePatch {
        custom_llm: Some(VoiceLlmPatch {
            qwen_model: Some(args.id.as_str().to_owned()),
            ..VoiceLlmPatch::default()
        }),
        ..VoicePatch::default()
    })?;
    Ok(())
}

pub(crate) async fn save_endpoint(app: App, args: VoiceEndpointSaveArgs) -> Result<(), RpcError> {
    app.state::<VoiceHandle>().patch(VoicePatch {
        custom_llm: Some(VoiceLlmPatch {
            endpoint: Some(VoiceEndpointPatch {
                compat: Some(args.compat),
                base_url: Some(args.base_url),
                model: Some(args.model),
            }),
            ..VoiceLlmPatch::default()
        }),
        ..VoicePatch::default()
    })?;
    if let Some(key) = args.api_key {
        if app.state::<Voice>().0.is_none() {
            return Err(RpcError::internal("voice host unavailable"));
        }
        scd_voice_agent::set_llm_api_key(&app, &key)?;
    }
    Ok(())
}

pub(crate) async fn clear_api_key(app: App, _: ()) -> Result<(), RpcError> {
    if app.state::<Voice>().0.is_some() {
        scd_voice_agent::clear_llm_api_key(&app)?;
    }
    Ok(())
}

pub(crate) async fn test_endpoint(
    app: App,
    args: VoiceEndpointTestArgs,
) -> Result<VoiceEndpointTestResult, RpcError> {
    scd_voice_agent::test_llm_endpoint(&app, args).await
}

pub(crate) async fn list_models(
    app: App,
    args: VoiceEndpointModelsArgs,
) -> Result<VoiceEndpointModelsResult, RpcError> {
    scd_voice_agent::list_llm_models(&app, args).await
}
