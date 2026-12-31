use std::fs::{self, OpenOptions};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let path = std::env::temp_dir().join("rbe_create.txt");
    fs::write(&path, "first\n")?;

    let mut file = OpenOptions::new().append(true).open(&path)?;
    writeln!(file, "second")?;
    print!("{}", fs::read_to_string(&path)?);

    let again = OpenOptions::new().write(true).create_new(true).open(&path);
    println!("{}", again.is_err()); // it already exists
    fs::remove_file(&path)
}
