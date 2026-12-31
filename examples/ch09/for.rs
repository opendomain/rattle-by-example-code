fn main() {
    for n in 1..4 {
        print!("{n} ");
    }
    for n in (1..=3).rev() {
        print!("{n} ");
    }
    println!();
    let mut names = vec!["ada", "bo"];
    for name in names.iter_mut() {
        if *name == "bo" {
            *name = "boris";
        }
    }
    println!("{names:?}");
}
