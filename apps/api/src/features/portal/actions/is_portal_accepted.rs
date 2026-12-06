use std::net::IpAddr;

use crate::{app::state::AppState, core::action_error::ActionError};

pub async fn is_portal_accepted(state: &AppState, ip: &IpAddr) -> Result<bool, ActionError> {
    Ok(state.portal_clients().contains(ip))
}
