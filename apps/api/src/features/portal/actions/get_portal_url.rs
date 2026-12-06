use crate::{
    app::state::AppState,
    core::{action_error::ActionError, error_code::ErrorCode},
};

pub async fn get_portal_url(state: &AppState) -> Result<String, ActionError> {
    let config = state.config();

    if !config.captive_portal {
        return Err(ActionError::NotFound(ErrorCode::PortalDisabled));
    }

    Ok(format!(
        "http://{}:{}/?t={}",
        config.bind,
        config.port,
        state.session().token()
    ))
}
