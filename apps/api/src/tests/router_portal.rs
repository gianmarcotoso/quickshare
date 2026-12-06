use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};

use crate::tests::support::{json, portal_test_app, test_app};

fn probe(host: &str, path: &str) -> Request<Body> {
    Request::get(path)
        .header(header::HOST, host)
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn without_the_portal_nothing_answers_connectivity_checks() {
    let app = test_app();

    let response = app
        .send(probe("captive.apple.com", "/hotspot-detect.html"))
        .await;
    assert_ne!(response.status(), StatusCode::FOUND);

    for request in [
        Request::get("/api/portal").body(Body::empty()).unwrap(),
        Request::post("/api/portal/accept")
            .body(Body::empty())
            .unwrap(),
    ] {
        let response = app.send(request).await;
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(json(response).await["code"], "ERR_PORTAL_DISABLED");
    }
}

#[tokio::test]
async fn connectivity_checks_lead_to_the_portal_until_the_link_is_taken() {
    let app = portal_test_app();

    for (host, path) in [
        ("captive.apple.com", "/hotspot-detect.html"),
        ("connectivitycheck.gstatic.com", "/generate_204"),
        ("www.msftconnecttest.com", "/connecttest.txt"),
    ] {
        let response = app.send(probe(host, path)).await;

        assert_eq!(response.status(), StatusCode::SEE_OTHER, "{host}");
        assert_eq!(
            response.headers()[header::LOCATION],
            "http://127.0.0.1:0/portal"
        );
    }

    let response = app.send(probe("127.0.0.1:0", "/api/portal")).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        json(response).await["url"],
        format!("http://127.0.0.1:0/?t={}", app.state.session().token())
    );

    let response = app
        .send(
            Request::post("/api/portal/accept")
                .header(header::HOST, "127.0.0.1:0")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .send(probe("captive.apple.com", "/hotspot-detect.html"))
        .await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert!(String::from_utf8_lossy(&body).contains("<TITLE>Success</TITLE>"));

    let response = app
        .send(probe("connectivitycheck.gstatic.com", "/generate_204"))
        .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app
        .send(probe("www.msftconnecttest.com", "/connecttest.txt"))
        .await;
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    assert_eq!(body.as_ref(), b"Microsoft Connect Test");
}

#[tokio::test]
async fn the_portal_leaves_requests_to_quickshare_alone() {
    let app = portal_test_app();

    let response = app
        .send(
            Request::get("/api/session")
                .header(header::HOST, "127.0.0.1:0")
                .header(header::AUTHORIZATION, app.bearer())
                .body(Body::empty())
                .unwrap(),
        )
        .await;
    assert_eq!(response.status(), StatusCode::NO_CONTENT);

    let response = app.create_batch().await;
    assert!(!response.is_empty());
}
