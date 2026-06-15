use std::net::SocketAddr;

use cmdproto::PacketTos;
use toolcraft_jwt::Claims;

use crate::error;

#[derive(Debug, Clone)]
pub struct GameRequest {
    pub peer: SocketAddr,
    pub packet: PacketTos,
    #[allow(dead_code)]
    pub claims: Option<Claims>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameResponse {
    Reply(Vec<u8>),
    NoReply,
}

impl GameResponse {
    pub fn into_reply(self) -> Option<Vec<u8>> {
        match self {
            Self::Reply(bytes) => Some(bytes),
            Self::NoReply => None,
        }
    }
}

impl From<Option<Vec<u8>>> for GameResponse {
    fn from(value: Option<Vec<u8>>) -> Self {
        match value {
            Some(bytes) => Self::Reply(bytes),
            None => Self::NoReply,
        }
    }
}

#[derive(Debug)]
pub struct GameRouteOutput(pub error::Result<GameResponse>);

impl From<GameResponse> for GameRouteOutput {
    fn from(value: GameResponse) -> Self {
        Self(Ok(value))
    }
}

impl From<error::Result<Option<Vec<u8>>>> for GameRouteOutput {
    fn from(value: error::Result<Option<Vec<u8>>>) -> Self {
        Self(value.map(GameResponse::from))
    }
}

impl From<cmdproto::Result<Option<Vec<u8>>>> for GameRouteOutput {
    fn from(value: cmdproto::Result<Option<Vec<u8>>>) -> Self {
        Self(value.map(GameResponse::from).map_err(Into::into))
    }
}
