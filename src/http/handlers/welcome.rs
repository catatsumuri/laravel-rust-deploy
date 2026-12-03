use laravel::inertia::{self, Page, props};

pub async fn show() -> Page {
    inertia::render("Welcome", props! {
        laravelVersion => laravel::VERSION,
        message => "Deployment successful via deploy.sh",
    })
}
