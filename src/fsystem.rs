use std::{
    fs, io,
    path::{Path, PathBuf},
};
pub fn get_fpaths_from_dirs(dir: &Path) -> io::Result<Vec<PathBuf>> {
    let mut paths: Vec<PathBuf> = Vec::new();
    if !dir.is_dir() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "not a dir"));
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            paths.append(&mut get_fpaths_from_dirs(&path)?);
        } else {
            paths.push(path);
        }
    }
    return Ok(paths);
}

pub fn replace_word_in_fname(path: &Path, old_word: &str, new_word: &str) -> io::Result<()> {
    let Some(fname) = path.file_name() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "нет имени файла".to_string(),
        ));
    };

    let new_fname = fname.to_string_lossy().replace(old_word, new_word);

    let Some(parent) = path.parent() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "нет родительской папки",
        ));
    };

    let new_path = parent.join(new_fname.trim());
    fs::rename(path, new_path)?;
    Ok(())
}
