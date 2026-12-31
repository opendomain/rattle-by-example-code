use std::path::{Path, PathBuf};

fn output_for(input: &Path, folder: &Path) -> Option<PathBuf> {
    let name = input.file_stem()?;
    Some(folder.join(name).with_extension("out"))
}

fn main() {
    let input = Path::new("/srv/jobs/poster.final.pdf");
    println!("{:?}", output_for(input, Path::new("done")));
    println!("{}", input.is_absolute());
    println!("{}", input.starts_with("/srv"));
    for part in input.components() {
        print!("{:?} ", part.as_os_str());
    }
    println!();
}
