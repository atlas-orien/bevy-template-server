use thiserror::Error;

#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum Error {
    #[error("config error: {0}")]
    Config(#[from] toolcraft_config::error::Error),

    #[error("udp error: {0:?}")]
    Udp(msrt_udp::Error),

    #[error("cmdproto error: {0}")]
    Cmdproto(#[from] cmdproto::Error),

    #[error("jwt error: {0}")]
    Jwt(#[from] toolcraft_jwt::error::Error),

    #[error("route error: {0}")]
    Route(#[from] fnroute::RouteError),

    #[error("custom error: {0}")]
    Custom(String),
}

pub type Result<T, E = Error> = core::result::Result<T, E>;

impl From<msrt_udp::Error> for Error {
    fn from(value: msrt_udp::Error) -> Self {
        Self::Udp(value)
    }
}
