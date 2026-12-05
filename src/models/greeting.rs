use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Greeting {
    pub title: String,
}

impl Greeting {
    pub fn hello_world() -> Self {
        Self {
            title: "Hello World".to_owned(),
        }
    }
}
