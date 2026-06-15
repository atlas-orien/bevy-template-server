use fnroute::{RouteContext, Router};
use tracing::info;

use crate::{
    dto::{GameRequest, GameResponse, GameRouteOutput},
    error::Result,
    handlers,
};

pub type GameRouter = Router<GameRouteOutput>;

pub fn create_routes() -> GameRouter {
    Router::<GameRouteOutput>::new().route("cmd/1001", handlers::login)
}

pub async fn handle_packet(router: &GameRouter, bytes: &[u8]) -> Result<Option<Vec<u8>>> {
    let packet = cmdproto::decode_packet_tos(bytes)?;
    let route = format!("cmd/{}", packet.cmd);
    let output = match router
        .call_with(RouteContext::new(route).input(GameRequest { packet }))
        .await
    {
        Ok(output) => output,
        Err(fnroute::RouteError::NotFound { route }) => {
            info!("unknown {route}");
            return Ok(GameResponse::NoReply.into_reply());
        }
        Err(error) => return Err(error.into()),
    };

    Ok(output.0?.into_reply())
}
