use std::sync::Arc;

#[derive(Clone)]
pub struct State {
    pub probe_service: Arc<tickr_app::ProbeService>,
}
