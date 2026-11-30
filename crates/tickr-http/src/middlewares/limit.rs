use std::error::Error;

#[derive(Debug)]
pub struct LimitOptions {
    pub max_body_bytes: u64,
}

pub fn build(
    options: &LimitOptions,
) -> Result<tower_http::limit::RequestBodyLimitLayer, Box<dyn Error>> {
    let limit =
        tower_http::limit::RequestBodyLimitLayer::new(usize::try_from(options.max_body_bytes)?);
    Ok(limit)
}
