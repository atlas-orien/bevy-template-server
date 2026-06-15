use cmdproto::{Cmd, M1001Toc, M1001Tos};
use fnroute::Input;
use tracing::info;

use crate::dto::GameRequest;

pub async fn login(Input(request): Input<GameRequest>) -> cmdproto::Result<Option<Vec<u8>>> {
    let packet = request.packet;
    let login: M1001Tos = cmdproto::decode_payload(&packet.payload)?;
    info!(
        "cmd=1001 seq={} username={} password={}",
        packet.seq, login.username, login.password
    );

    let reply = M1001Toc {
        code: 0,
        token: format!("token-for-{}", login.username),
        message: "login ok".to_string(),
    };

    Ok(Some(cmdproto::encode_toc(
        Cmd::Cmd1001 as u32,
        packet.seq,
        0,
        &reply,
    )?))
}
