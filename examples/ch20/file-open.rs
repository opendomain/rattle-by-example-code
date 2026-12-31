use std::fs::File;
use std::io::{ErrorKind, Read};

fn main() {
    let path = std::env::temp_dir().join("rbe_no_such_file");
    match File::open(&path) {
        Ok(mut file) => {
            let mut text = String::new();
            match file.read_to_string(&mut text) {
                Ok(n) => println!("{n} bytes"),
                Err(e) => println!("unreadable: {e}"),
            }
        }
        Err(e) if e.kind() == ErrorKind::NotFound => println!("no such file"),
        Err(e) => println!("cannot open: {e}"),
    }
}
