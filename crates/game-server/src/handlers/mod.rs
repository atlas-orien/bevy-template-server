use cmdproto::{Cmd, M1001Toc, M1001Tos};
use fnroute::{Input, State};
use tracing::info;

use crate::{dto::GameRequest, error::Result, state::GameState};

pub async fn login(
    Input(request): Input<GameRequest>,
    State(state): State<GameState>,
) -> Result<Option<Vec<u8>>> {
    let packet = request.packet;
    let login: M1001Tos = cmdproto::decode_payload(&packet.payload)?;
    let claims = state.authenticate(request.peer, &login.token)?;
    info!("cmd=1001 seq={} user_id={}", packet.seq, claims.sub);

    let reply = M1001Toc {};

    Ok(Some(cmdproto::encode_toc(
        Cmd::Cmd1001 as u32,
        packet.seq,
        0,
        &reply,
    )?))
}
