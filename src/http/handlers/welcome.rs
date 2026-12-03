use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render("Welcome", props! {
        laravelVersion => laravel::VERSION,
        message => "Deployed via GitHub Actions and Amazon S3",
    })
}
