use tracing_appender::rolling;
use tracing_subscriber::EnvFilter;

static mut GUARD: Option<tracing_appender::non_blocking::WorkerGuard> = None;

pub fn init_tracing_to_file() {
    let file_appender = rolling::daily("logs", "game-server.log");
    let (non_blocking, guard) = tracing_appender::non_blocking(file_appender);

    unsafe {
        GUARD = Some(guard);
    }

    tracing_subscriber::fmt()
        .with_writer(non_blocking)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(true)
        .init();
}
