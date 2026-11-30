use std::error::Error;

pub async fn build_state() -> Result<tickr_http::State, Box<dyn Error>> {
    Ok(tickr_http::State {})
}
