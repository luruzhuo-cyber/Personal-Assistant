use serde::Serialize;
#[derive(Clone, Serialize)]
pub struct Draft {
    pub module: String,
    pub title: String,
    pub content: String,
    pub updated_at: String,
}
