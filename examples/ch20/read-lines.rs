use std::fs;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join("rbe_lines.txt");
    fs::write(&path, "3\n\n11\nnot a number\n")?;

    let mut total = 0u32;
    for (number, line) in BufReader::new(fs::File::open(&path)?).lines().enumerate() {
        match line?.trim() {
            "" => {}
            text => match text.parse::<u32>() {
                Ok(n) => total += n,
                Err(_) => println!("line {} skipped", number + 1),
            },
        }
    }
    println!("{total}");
    fs::remove_file(&path)
}
