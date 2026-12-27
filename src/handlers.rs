use askama::Template;
use axum::{extract::State, response::Html};
use tracing::info;

use crate::{error::AppError, state::AppState};

#[derive(Template)]
#[template(path = "hello.html")]
pub struct HelloTemplate {
    pub name: String,
}

{% if use_sqlite -%}
pub async fn hello_handler(State(state): State<AppState>) -> Result<Html<String>, AppError> {
    info!(has_db = state.db.is_some(), "Handling hello request");
{%- else -%}
pub async fn hello_handler(State(_state): State<AppState>) -> Result<Html<String>, AppError> {
    info!("Handling hello request");
{%- endif %}
    let template = HelloTemplate {
        name: "Axum User".to_string(),
    };
    Ok(Html(template.render()?))
}
