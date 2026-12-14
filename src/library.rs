use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Extensions des fichiers reconnus comme audio
const AUDIO_EXTENSIONS: [&str; 4] = ["mp3", "flac", "wav", "ogg"];

/// Vrai si le fichier a une extension audio, sans tenir compte des majuscules
fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| AUDIO_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

/// Parcourt les dossiers et leurs sous-dossiers,
/// et renvoie tous les fichiers audio trouvés, triés par chemin
pub fn scan(folders: &[PathBuf]) -> Vec<PathBuf> {
    let mut tracks: Vec<PathBuf> = folders
        .iter()
        .flat_map(WalkDir::new)
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .filter(|path| is_audio(path))
        .collect();
    tracks.sort();
    tracks
}
