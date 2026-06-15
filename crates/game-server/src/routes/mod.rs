use std::net::SocketAddr;

use fnroute::{RouteContext, Router};
use tracing::{info, warn};

use crate::{
    dto::{GameRequest, GameResponse, GameRouteOutput},
    error::Result,
    handlers,
    state::GameState,
};

pub struct GameRouter {
    inner: Router<GameRouteOutput, GameState>,
    state: GameState,
}

const LOGIN_CMD: u32 = cmdproto::Cmd::Cmd1001 as u32;

pub fn create_routes(state: GameState) -> GameRouter {
    let inner = Router::<GameRouteOutput>::new()
        .with_state(state.clone())
        .route("cmd/1001", handlers::login);
    GameRouter { inner, state }
}

pub async fn handle_packet(
    router: &GameRouter,
    peer: SocketAddr,
    bytes: &[u8],
) -> Result<Option<Vec<u8>>> {
    let packet = cmdproto::decode_packet_tos(bytes)?;
    let claims = router_state_claims(router, peer)?;

    if packet.cmd != LOGIN_CMD && claims.is_none() {
        warn!("{peer}: unauthenticated cmd={}", packet.cmd);
        return Ok(GameResponse::NoReply.into_reply());
    }

    let route = format!("cmd/{}", packet.cmd);
    let output = match router
        .inner
        .call_with(RouteContext::new(route).input(GameRequest {
            peer,
            packet,
            claims,
        }))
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

impl GameRouter {
    pub fn state(&self) -> &GameState {
        &self.state
    }
}

fn router_state_claims(
    router: &GameRouter,
    peer: SocketAddr,
) -> Result<Option<toolcraft_jwt::Claims>> {
    router.state.claims_for(peer)
}
