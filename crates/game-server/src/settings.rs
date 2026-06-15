use msrt_udp::EngineConfig;
use serde::Deserialize;
use toolcraft_config::load_settings;

use crate::error::Result;

#[derive(Debug, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub game: GameCfg,
    pub jwt_verify: JwtVerifyRemoteCfg,
}

#[derive(Debug, Deserialize)]
pub struct GameCfg {
    #[serde(default = "default_bind")]
    pub bind: String,
    #[serde(default)]
    pub engine: EngineCfg,
}

#[derive(Debug, Clone, Deserialize)]
pub struct JwtVerifyRemoteCfg {
    pub url: String,
    pub header: String,
    pub token: String,
}

impl Default for GameCfg {
    fn default() -> Self {
        Self {
            bind: default_bind(),
            engine: EngineCfg::default(),
        }
    }
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct EngineCfg {
    #[serde(default = "default_retransmit_timeout_ms")]
    pub retransmit_timeout_ms: u64,
    #[serde(default = "default_max_retransmit_attempts")]
    pub max_retransmit_attempts: u8,
}

impl Default for EngineCfg {
    fn default() -> Self {
        Self {
            retransmit_timeout_ms: default_retransmit_timeout_ms(),
            max_retransmit_attempts: default_max_retransmit_attempts(),
        }
    }
}

impl From<EngineCfg> for EngineConfig {
    fn from(value: EngineCfg) -> Self {
        Self {
            retransmit_timeout_ms: value.retransmit_timeout_ms,
            max_retransmit_attempts: value.max_retransmit_attempts,
            ..EngineConfig::default()
        }
    }
}

impl Settings {
    pub fn load(config_path: &str) -> Result<Self> {
        Ok(load_settings(config_path)?)
    }
}

fn default_bind() -> String {
    "127.0.0.1:7000".to_string()
}

fn default_retransmit_timeout_ms() -> u64 {
    250
}

fn default_max_retransmit_attempts() -> u8 {
    8
}
