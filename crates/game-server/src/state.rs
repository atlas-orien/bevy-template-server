use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, RwLock},
};

use toolcraft_jwt::{Claims, VerifyJwt};

use crate::error::{Error, Result};

#[derive(Clone)]
pub struct GameState {
    inner: Arc<GameStateInner>,
}

struct GameStateInner {
    jwt: Arc<VerifyJwt>,
    sessions: RwLock<HashMap<SocketAddr, GameSession>>,
}

#[derive(Debug, Clone)]
pub struct GameSession {
    pub claims: Claims,
}

impl GameState {
    pub fn new(jwt: Arc<VerifyJwt>) -> Self {
        Self {
            inner: Arc::new(GameStateInner {
                jwt,
                sessions: RwLock::new(HashMap::new()),
            }),
        }
    }

    pub fn authenticate(&self, peer: SocketAddr, token: &str) -> Result<Claims> {
        let claims = self.inner.jwt.validate_token(token)?;
        let mut sessions = self
            .inner
            .sessions
            .write()
            .map_err(|_| Error::Custom("game session lock poisoned".to_string()))?;
        sessions.insert(
            peer,
            GameSession {
                claims: claims.clone(),
            },
        );
        Ok(claims)
    }

    pub fn claims_for(&self, peer: SocketAddr) -> Result<Option<Claims>> {
        let sessions = self
            .inner
            .sessions
            .read()
            .map_err(|_| Error::Custom("game session lock poisoned".to_string()))?;
        Ok(sessions.get(&peer).map(|session| session.claims.clone()))
    }

    pub fn disconnect(&self, peer: SocketAddr) -> Result<()> {
        let mut sessions = self
            .inner
            .sessions
            .write()
            .map_err(|_| Error::Custom("game session lock poisoned".to_string()))?;
        sessions.remove(&peer);
        Ok(())
    }
}
