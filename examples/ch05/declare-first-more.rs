fn label(pages: u32) -> String {
    let size;
    let surcharge;
    match pages {
        0 => return "nothing to print".to_string(), // this path assigns nothing
        1..=10 => {
            size = "small";
            surcharge = 0;
        }
        _ => {
            size = "large";
            surcharge = pages / 10;
        }
    }
    format!("{size}, surcharge {surcharge}")
}

fn main() {
    for pages in [0, 4, 45] {
        println!("{}", label(pages));
    }
}
