use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::path::PathBuf;

/// Configuration de l'application, sauvegardée dans un fichier TOML
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Config {
    /// Dossiers de musique choisis par l'utilisateur
    pub folders: Vec<PathBuf>,
}

impl Config {
    /// Chemin du fichier de config, sous Linux : ~/.config/bitruisseau/config.toml
    fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("bitruisseau")
            .join("config.toml")
    }

    /// Lit la config depuis le disque.
    /// Si le fichier n'existe pas ou est illisible, renvoie une config vide :
    /// c'est le cas du tout premier démarrage.
    pub fn load() -> Config {
        fs::read_to_string(Self::path())
            .ok()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Écrit la config sur le disque, en créant le dossier si besoin.
    pub fn save(&self) -> io::Result<()> {
        let path = Self::path();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let text = toml::to_string(self).map_err(io::Error::other)?;
        fs::write(path, text)
    }
}
