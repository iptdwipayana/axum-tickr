use std::error::Error;

pub fn build() -> Result<
    tower_http::trace::TraceLayer<
        tower_http::classify::SharedClassifier<tower_http::classify::ServerErrorsAsFailures>,
    >,
    Box<dyn Error>,
> {
    Ok(tower_http::trace::TraceLayer::new_for_http())
}
