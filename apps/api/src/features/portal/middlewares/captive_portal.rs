use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, Request, State},
    http::{StatusCode, header},
    middleware::Next,
    response::{Html, IntoResponse, Redirect, Response},
};

use crate::{
    app::state::AppState,
    features::portal::{
        actions::is_portal_accepted::is_portal_accepted, constants::PORTAL_PATH,
        libs::connectivity_check_body::connectivity_check_body,
    },
    libs::host_name::host_name,
};

pub async fn captive_portal(
    State(state): State<AppState>,
    ConnectInfo(address): ConnectInfo<SocketAddr>,
    request: Request,
    next: Next,
) -> Response {
    let config = state.config();
    let foreign = request
        .headers()
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|host| host_name(host) != config.bind);

    if !config.captive_portal || !foreign {
        return next.run(request).await;
    }

    let ip = address.ip().to_canonical();

    match is_portal_accepted(&state, &ip).await {
        Ok(true) => match connectivity_check_body(request.uri().path()) {
            Some(body) => Html(body).into_response(),
            None => StatusCode::NO_CONTENT.into_response(),
        },
        Ok(false) => Redirect::to(&format!(
            "http://{}:{}{PORTAL_PATH}",
            config.bind, config.port
        ))
        .into_response(),
        Err(error) => error.into_response(),
    }
}
