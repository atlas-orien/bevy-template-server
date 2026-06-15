mod dto;
mod error;
mod handlers;
mod logging;
mod routes;
mod server;
mod settings;

use error::Result;
use settings::Settings;

use crate::logging::init_tracing_to_file;

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing_to_file();
    let settings = Settings::load("config/services.toml")?;
    let router = routes::create_routes();
    server::start(&settings.game.bind, settings.game.engine.into(), router).await
}
