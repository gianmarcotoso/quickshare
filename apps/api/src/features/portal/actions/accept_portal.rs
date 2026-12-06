use std::net::IpAddr;

use crate::{
    app::state::AppState,
    core::{action_error::ActionError, error_code::ErrorCode},
};

pub async fn accept_portal(state: &AppState, ip: IpAddr) -> Result<(), ActionError> {
    if !state.config().captive_portal {
        return Err(ActionError::NotFound(ErrorCode::PortalDisabled));
    }

    state.portal_clients().insert(ip);

    tracing::info!(%ip, "captive portal accepted");

    Ok(())
}
