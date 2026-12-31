use std::{fs, io};

fn main() -> io::Result<()> {
    let root = std::env::temp_dir().join("rbe_shop");
    fs::create_dir_all(root.join("jobs"))?;
    fs::write(root.join("jobs/a.txt"), "hi")?;
    fs::rename(root.join("jobs/a.txt"), root.join("jobs/b.txt"))?;
    for entry in fs::read_dir(root.join("jobs"))? {
        println!("{}", entry?.file_name().to_string_lossy());
    }
    println!("{}", fs::read_to_string(root.join("jobs/b.txt"))?);
    fs::remove_dir_all(root)
}
