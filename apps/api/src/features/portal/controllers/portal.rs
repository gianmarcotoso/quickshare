use axum::{Json, extract::State, http::StatusCode};

use crate::{
    app::state::AppState,
    core::{action_error::ActionError, error_code::ErrorDto},
    features::{
        portal::{
            actions::{accept_portal::accept_portal, get_portal_url::get_portal_url},
            dtos::responses::portal_dto::PortalDto,
        },
        uploads::types::uploader::Uploader,
    },
};

#[utoipa::path(
    get,
    path = "/portal",
    tag = "portal",
    operation_id = "getPortal",
    responses(
        (status = 200, description = "Link of the session to open in the browser", body = PortalDto),
        (status = 404, description = "ERR_PORTAL_DISABLED", body = ErrorDto),
    )
)]
pub async fn get(State(state): State<AppState>) -> Result<Json<PortalDto>, ActionError> {
    let url = get_portal_url(&state).await?;

    Ok(Json(PortalDto { url }))
}

#[utoipa::path(
    post,
    path = "/portal/accept",
    tag = "portal",
    operation_id = "acceptPortal",
    responses(
        (status = 204, description = "The device saw the link: its connectivity checks now succeed"),
        (status = 404, description = "ERR_PORTAL_DISABLED", body = ErrorDto),
    )
)]
pub async fn accept(
    State(state): State<AppState>,
    uploader: Uploader,
) -> Result<StatusCode, ActionError> {
    accept_portal(&state, uploader.ip).await?;

    Ok(StatusCode::NO_CONTENT)
}
