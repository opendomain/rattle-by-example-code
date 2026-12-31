use std::fs;
use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join("rbe_jobs.txt");
    let mut file = fs::File::create(&path)?;
    writeln!(file, "poster")?;
    writeln!(file, "flyer")?;
    for line in io::BufReader::new(fs::File::open(&path)?).lines() {
        println!("{}", line?);
    }
    fs::remove_file(&path)
}
