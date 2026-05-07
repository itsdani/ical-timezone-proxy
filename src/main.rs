use core::str;

use axum::{response::IntoResponse, routing, Router};
use tokio;

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", routing::get(|| async { "Hello, World!" }))
        .route("fixed-ical-tz", routing::get(fixed_ical_tz));

    // run our app with hyper, listening globally on port 3000
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn fixed_ical_tz() -> impl IntoResponse {
    if let Ok(ical) = reqwest::get(concat!(
        "https://outlook.office365.com/owa",
        "/calendar/6cc4a26d34304941bc08379c3fe7cc19@turbine.ai/",
        "8c72487f4bde4dae99e6049d2d1388562884402400526593930/",
        "S-1-8-2782214376-2844207980-1363024933-3266338790/",
        "reachcalendar.ics"
    ))
    .await
    {
        return (
            axum::http::StatusCode::OK,
            [(
                axum::http::header::CONTENT_TYPE,
                "text/calendar; charset=utf-8",
            )],
            str::from_utf8(&ical.bytes().await.unwrap())
                .unwrap()
                .to_owned(),
        );
    }
    return (
        axum::http::StatusCode::INTERNAL_SERVER_ERROR,
        [(axum::http::header::CONTENT_TYPE, "text/html; charset=utf-8")],
        "error :(".to_owned(),
    );
}
