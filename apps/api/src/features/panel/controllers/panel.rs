use axum::{
    extract::Request,
    http::{StatusCode, header},
    response::{Html, IntoResponse, Response},
};

use crate::{
    core::app_config::API_PATH,
    features::panel::{
        constants::{INDEX, REVALIDATE_CACHE},
        libs::asset_cache_control::asset_cache_control,
        panel_assets::{PanelAssets, index_html},
    },
};

pub async fn asset(request: Request) -> Response {
    let path = request.uri().path().trim_start_matches('/');

    if path
        .strip_prefix(API_PATH.trim_start_matches('/'))
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    {
        return StatusCode::NOT_FOUND.into_response();
    }

    if !path.is_empty()
        && path != INDEX
        && let Some(file) = PanelAssets::get(path)
    {
        return (
            [
                (header::CONTENT_TYPE, file.metadata.mimetype()),
                (header::CACHE_CONTROL, asset_cache_control(path)),
            ],
            file.data,
        )
            .into_response();
    }

    if path
        .rsplit('/')
        .next()
        .is_some_and(|name| name.contains('.'))
    {
        return StatusCode::NOT_FOUND.into_response();
    }

    match index_html() {
        Some(html) => ([(header::CACHE_CONTROL, REVALIDATE_CACHE)], Html(html)).into_response(),
        None => StatusCode::NOT_FOUND.into_response(),
    }
}
