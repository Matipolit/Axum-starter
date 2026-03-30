use axum::{
    extract::State,
    response::Html,
};
use askama::Template;
use crate::state::AppState;
use tracing::info;

#[derive(Template)]
#[template(path = "hello.html")]
pub struct HelloTemplate {
    pub name: String,
}

pub async fn hello_handler(State(_state): State<AppState>) -> Html<String> {
    info!("Handling hello request");
    let template = HelloTemplate {
        name: "Axum User".to_string(),
    };
    Html(template.render().unwrap())
}
