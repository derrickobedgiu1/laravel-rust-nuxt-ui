use laravel::head::{self, Head};
use laravel::inertia::{self, Page};

pub async fn edit() -> Page {
    head::merge(Head::new().title("Appearance settings"));

    inertia::render("settings/Appearance", ())
}
