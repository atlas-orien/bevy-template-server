use std::time::{Duration, Instant};

use msrt_udp::{EngineConfig, UdpServer, UdpServerEvent};
use tokio::time::sleep;
use tracing::{error, info};

use crate::{error::Result, routes};

const IDLE_TIMEOUT: Duration = Duration::from_secs(30);
const LOOP_SLEEP: Duration = Duration::from_millis(10);

pub async fn start(bind: &str, engine: EngineConfig, router: routes::GameRouter) -> Result<()> {
    let mut server = UdpServer::<16>::bind_with_config(bind, engine).await?;
    info!("game server listening on {}", server.local_addr()?);

    let mut next_idle_sweep = Instant::now() + Duration::from_secs(1);

    loop {
        match server.tick().await? {
            UdpServerEvent::Message { peer, message } if message.as_bytes() != [0] => {
                match routes::handle_packet(&router, peer, message.as_bytes()).await {
                    Ok(Some(reply)) => {
                        let _ = server.send_to(peer, &reply)?;
                    }
                    Ok(None) => {}
                    Err(error) => {
                        error!("{peer}: invalid game packet: {error}");
                    }
                }
            }
            UdpServerEvent::Message { .. } | UdpServerEvent::Idle => {}
            UdpServerEvent::SendFailed { peer, failed } => {
                error!("{peer}: send failed: {failed:?}; disconnecting peer");
                let _ = router.state().disconnect(peer);
                server.disconnect(peer);
            }
        }

        if next_idle_sweep <= Instant::now() {
            let disconnected = server.disconnect_idle(IDLE_TIMEOUT.as_millis() as u64);
            if disconnected > 0 {
                info!("disconnected {disconnected} idle peer(s)");
            }
            next_idle_sweep = Instant::now() + Duration::from_secs(1);
        }

        sleep(LOOP_SLEEP).await;
    }
}
