use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub wanikani_api_key: String,
    pub bunpro_email: String,
    pub bunpro_password: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            wanikani_api_key: String::from("your-wanikani-api-key"),
            bunpro_email: String::from("your-bunpro-email"),
            bunpro_password: String::from("your-bunpro-password"),
        }
    }
}

pub fn load_toml_config() -> Result<Config> {
    let config_path = dirs::config_dir()
        .expect("Could not find config directory")
        .join("wkbp")
        .join("config.toml");

    if !config_path.exists() {
        std::fs::create_dir_all(config_path.parent().unwrap())?;
        std::fs::write(&config_path, toml::to_string(&Config::default())?)?;
        eprintln!("Config created at {:?} — please fill it in.", config_path);
        std::process::exit(1);
    }

    let config: Config = toml::from_str(&std::fs::read_to_string(&config_path)?)?;
    Ok(config)
}
