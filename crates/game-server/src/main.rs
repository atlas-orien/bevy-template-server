mod clients;
mod dto;
mod error;
mod handlers;
mod logging;
mod routes;
mod server;
mod settings;
mod state;
mod statics;

use std::sync::Arc;

use clients::auth_client::fetch_verify_jwt;
use error::Result;
use settings::Settings;
use state::GameState;

use crate::{logging::init_tracing_to_file, statics::request_client::init_request_client};

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing_to_file();
    let settings = Settings::load("config/services.toml")?;
    let internal_base_url = settings
        .jwt_verify
        .url
        .trim_end_matches("/jwt_verify_config")
        .to_owned();
    init_request_client(
        internal_base_url,
        settings.jwt_verify.header.clone(),
        settings.jwt_verify.token.clone(),
    )?;
    let jwt = Arc::new(fetch_verify_jwt().await?);
    let state = GameState::new(jwt);
    let router = routes::create_routes(state);
    server::start(&settings.game.bind, settings.game.engine.into(), router).await
}
