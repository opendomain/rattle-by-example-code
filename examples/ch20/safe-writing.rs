use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

fn save(path: &Path, lines: &[String]) -> io::Result<()> {
    let temporary = path.with_extension("tmp"); // assumes one writer at a time
    {
        let mut file = io::BufWriter::new(fs::File::create(&temporary)?);
        for line in lines {
            writeln!(file, "{line}")?;
        }
        file.flush()?; // report a failure now, not silently at drop
        file.get_ref().sync_all()?; // on disk before it takes the old file's place
    }
    fs::rename(&temporary, path)?;
    sync_folder(path)
}

/// The rename is an entry in the folder, so the folder needs syncing too.
#[cfg(unix)]
fn sync_folder(path: &Path) -> io::Result<()> {
    match path.parent() {
        Some(folder) if !folder.as_os_str().is_empty() => fs::File::open(folder)?.sync_all(),
        _ => fs::File::open(".")?.sync_all(),
    }
}

#[cfg(not(unix))]
fn sync_folder(_path: &Path) -> io::Result<()> {
    Ok(()) // the standard library cannot open a folder to sync it here
}

fn load(path: &Path) -> io::Result<Vec<String>> {
    match fs::File::open(path) {
        Ok(file) => BufReader::new(file).lines().collect(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

fn main() -> io::Result<()> {
    let dir: PathBuf = std::env::temp_dir().join(format!("shop-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let path = dir.join("jobs.txt");

    println!("{:?}", load(&path)?);
    let mut jobs = load(&path)?;
    jobs.push("flyers 100".to_string());
    jobs.push("posters 2".to_string());
    save(&path, &jobs)?;
    println!("{:?}", load(&path)?);
    println!("{:?}", path.file_name());
    println!("{:?}", path.extension());
    println!("{}", path.with_extension("tmp").exists());
    fs::remove_dir_all(&dir)
}
