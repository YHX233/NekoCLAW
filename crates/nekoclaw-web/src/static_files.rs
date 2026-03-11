use axum::{
    body::Body,
    http::{header, StatusCode},
    response::{IntoResponse, Response},
};

pub async fn serve_index() -> impl IntoResponse {
    let html = include_str!("../static/index.html");
    
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Body::from(html))
        .unwrap()
}

pub async fn serve_js() -> impl IntoResponse {
    let js = include_str!("../static/app.js");
    
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/javascript")
        .body(Body::from(js))
        .unwrap()
}

pub async fn serve_css() -> impl IntoResponse {
    let css = include_str!("../static/style.css");
    
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/css")
        .body(Body::from(css))
        .unwrap()
}
