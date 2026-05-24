use crate::db::dispatch_or_queue_task;
use crate::error::ApiError;
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    Json,
};
use shared::models::trolling::*;
use shared::protocol::command::*;

pub async fn set_overlay(
    State(state): State<AppState>,
    Path(hwid): Path<String>,
    Json(req): Json<OverlayRequest>,
) -> Result<Json<()>, ApiError> {
    dispatch_or_queue_task(&state, &hwid, PLUGIN_TROLLING, ACTION_SET_OVERLAY, &req).await?;
    Ok(Json(()))
}

pub async fn set_rotation(
    State(state): State<AppState>,
    Path(hwid): Path<String>,
    Json(req): Json<RotationRequest>,
) -> Result<Json<()>, ApiError> {
    dispatch_or_queue_task(&state, &hwid, PLUGIN_TROLLING, ACTION_SET_ROTATION, &req).await?;
    Ok(Json(()))
}

pub async fn set_taskbar(
    State(state): State<AppState>,
    Path(hwid): Path<String>,
    Json(req): Json<TaskbarRequest>,
) -> Result<Json<()>, ApiError> {
    dispatch_or_queue_task(&state, &hwid, PLUGIN_TROLLING, ACTION_SET_TASKBAR, &req).await?;
    Ok(Json(()))
}

pub async fn set_desktop(
    State(state): State<AppState>,
    Path(hwid): Path<String>,
    Json(req): Json<DesktopRequest>,
) -> Result<Json<()>, ApiError> {
    dispatch_or_queue_task(&state, &hwid, PLUGIN_TROLLING, ACTION_SET_DESKTOP, &req).await?;
    Ok(Json(()))
}

pub async fn set_input_lock(
    State(state): State<AppState>,
    Path(hwid): Path<String>,
    Json(req): Json<InputLockRequest>,
) -> Result<Json<()>, ApiError> {
    dispatch_or_queue_task(&state, &hwid, PLUGIN_TROLLING, ACTION_SET_INPUT_LOCK, &req).await?;
    Ok(Json(()))
}

pub async fn set_loop(
    State(state): State<AppState>,
    Path(hwid): Path<String>,
    Json(req): Json<LoopRequest>,
) -> Result<Json<()>, ApiError> {
    dispatch_or_queue_task(&state, &hwid, PLUGIN_TROLLING, ACTION_SET_LOOP, &req).await?;
    Ok(Json(()))
}

pub async fn set_volume(
    State(state): State<AppState>,
    Path(hwid): Path<String>,
    Json(req): Json<VolumeRequest>,
) -> Result<Json<()>, ApiError> {
    dispatch_or_queue_task(&state, &hwid, PLUGIN_TROLLING, ACTION_SET_VOLUME, &req).await?;
    Ok(Json(()))
}

pub async fn set_mic(
    State(state): State<AppState>,
    Path(hwid): Path<String>,
    Json(req): Json<MicRequest>,
) -> Result<Json<()>, ApiError> {
    dispatch_or_queue_task(&state, &hwid, PLUGIN_TROLLING, ACTION_SET_MIC, &req).await?;
    Ok(Json(()))
}

pub async fn set_wallpaper(
    State(state): State<AppState>,
    Path(hwid): Path<String>,
    Json(req): Json<WallpaperRequest>,
) -> Result<Json<()>, ApiError> {
    dispatch_or_queue_task(&state, &hwid, PLUGIN_TROLLING, ACTION_SET_WALLPAPER, &req).await?;
    Ok(Json(()))
}

pub async fn tts_speak(
    State(state): State<AppState>,
    Path(hwid): Path<String>,
    Json(req): Json<TtsRequest>,
) -> Result<Json<()>, ApiError> {
    dispatch_or_queue_task(&state, &hwid, PLUGIN_TROLLING, ACTION_TTS_SPEAK, &req).await?;
    Ok(Json(()))
}
