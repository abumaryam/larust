use laravel::inertia::{self, Page, props};

use crate::models::Greeting;

pub async fn show() -> Page {
    let greeting = Greeting::hello_world();

    inertia::render("Hello", props! { greeting })
}
