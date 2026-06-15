use cmdproto::PacketTos;

#[derive(Debug, Clone)]
pub struct GameRequest {
    pub packet: PacketTos,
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
pub struct GameRouteOutput(pub cmdproto::Result<GameResponse>);

impl From<GameResponse> for GameRouteOutput {
    fn from(value: GameResponse) -> Self {
        Self(Ok(value))
    }
}

impl From<cmdproto::Result<Option<Vec<u8>>>> for GameRouteOutput {
    fn from(value: cmdproto::Result<Option<Vec<u8>>>) -> Self {
        Self(value.map(GameResponse::from))
    }
}
