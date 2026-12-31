use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

fn save(path: &Path, lines: &[String]) -> io::Result<()> {
    let temporary = path.with_extension("tmp");
    {
        let mut file = io::BufWriter::new(fs::File::create(&temporary)?);
        for line in lines {
            writeln!(file, "{line}")?;
        }
        file.flush()?; // report a failure now, not silently at drop
    }
    fs::rename(&temporary, path)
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
