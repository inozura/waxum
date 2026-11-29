//! `CONSOLE_ENABLED=false` removes the browser console: its paths are no
//! longer exempt from bearer auth and no template route is mounted, while
//! the JSON API keeps working with `SUPERADMIN_TOKEN`.
mod common;

use axum::http::StatusCode;
use common::{call, req_get, Harness, TEST_TOKEN};

#[tokio::test]
async fn console_disabled_requires_bearer_and_api_still_works() {
    unsafe { std::env::set_var("CONSOLE_ENABLED", "false") };
    let h = Harness::new().await;
    let _ = &h.app;
    let app = waxum::console::mount(waxum::api::router::create_router())
        .layer(axum::middleware::from_fn_with_state(
            h.state.clone(),
            waxum::middleware::jwt::jwt_auth_middleware,
        ))
        .with_state(h.state.clone());

    let (status, _) = call(&app, req_get("/", None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = call(&app, req_get("/login", None)).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, _) = call(&app, req_get("/login", Some(TEST_TOKEN))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, body) = call(&app, req_get("/api/v1/info", Some(TEST_TOKEN))).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body.get("version").is_some());
}
