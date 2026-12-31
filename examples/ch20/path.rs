use std::path::Path;

fn main() {
    let path = Path::new("jobs/2026/poster.pdf");
    println!("{:?}", path.file_name());
    println!("{:?}", path.extension());
    println!("{}", path.parent().map(|p| p.display().to_string()).unwrap_or_default());
    println!("{}", path.with_extension("txt").display());
}
