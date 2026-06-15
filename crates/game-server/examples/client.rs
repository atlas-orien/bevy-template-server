use std::{
    env,
    time::{Duration, Instant},
};

use cmdproto::{Cmd, M1001Toc, M1001Tos};
use msrt_udp::{EngineConfig, UdpClient, UdpClientEvent};
use tokio::time::sleep;

const DEFAULT_SERVER: &str = "127.0.0.1:7000";
const LOOP_SLEEP: Duration = Duration::from_millis(10);
const TEST_TIMEOUT: Duration = Duration::from_secs(5);

#[tokio::main]
async fn main() -> msrt_udp::Result<()> {
    let server = env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_SERVER.to_string());
    let mut client = UdpClient::bind_with_config("127.0.0.1:0", &server, demo_config()).await?;
    client.connect()?;

    let login = M1001Tos {
        username: "alice".to_string(),
        password: "secret".to_string(),
    };
    let bytes = cmdproto::encode_tos(Cmd::Cmd1001 as u32, 1, &login).unwrap();
    let _ = client.send(&bytes)?;

    let deadline = Instant::now() + TEST_TIMEOUT;
    loop {
        match client.tick().await? {
            UdpClientEvent::Message(message) if message.as_bytes() != [0] => {
                let packet = cmdproto::decode_packet_toc(message.as_bytes()).unwrap();
                let reply: M1001Toc = cmdproto::decode_payload(&packet.payload).unwrap();
                println!(
                    "cmd={} seq={} code={} token={} message={}",
                    packet.cmd, packet.seq, reply.code, reply.token, reply.message
                );
                return Ok(());
            }
            UdpClientEvent::Message(_) | UdpClientEvent::Idle => {}
            UdpClientEvent::SendFailed(failed) => {
                println!("send failed: {failed:?}");
                return Ok(());
            }
            UdpClientEvent::TransportUnavailable { kind } => {
                println!("transport unavailable: {kind:?}");
                return Ok(());
            }
        }

        if Instant::now() >= deadline {
            println!("timeout waiting for protobuf reply");
            return Ok(());
        }

        sleep(LOOP_SLEEP).await;
    }
}

fn demo_config() -> EngineConfig {
    EngineConfig {
        retransmit_timeout_ms: 250,
        max_retransmit_attempts: 8,
        ..EngineConfig::default()
    }
}
