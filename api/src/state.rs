use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub conn: Arc<libsql::Connection>,
}
