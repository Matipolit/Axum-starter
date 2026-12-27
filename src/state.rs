{%- if use_sqlite %}
use sqlx::{Pool, Sqlite};

#[derive(Clone)]
pub struct AppState {
    pub db: Option<Pool<Sqlite>>,
}
{%- else %}
#[derive(Clone, Default)]
pub struct AppState {}
{%- endif %}
