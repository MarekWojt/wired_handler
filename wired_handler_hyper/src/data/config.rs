use serde::{Deserialize, Serialize};


fn default_addr() -> String {
    "127.0.0.1:8000".into()
}

/// The bind config for the HTTP part
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BindConfig {
    #[serde(default = "default_addr")]
    pub addr: String,
}

impl Default for BindConfig {
    fn default() -> Self {
        Self {
            addr: default_addr(),
        }
    }
}

#[cfg(feature = "diesel")]
/// The db config for the database part
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct DbConfig {
    #[serde(default)]
    pub addr: String,
}
