#[derive(Debug)]
enum Command {
    Price { pages: u32, colour: bool },
    Help,
}

fn parse(args: &[&str]) -> Result<Command, String> {
    match args {
        [] | ["help"] => Ok(Command::Help),
        ["price", pages, rest @ ..] => {
            let pages = pages.parse().map_err(|_| format!("'{pages}' is not a number"))?;
            let colour = match rest {
                [] => false,
                ["--colour"] => true,
                _ => return Err(format!("unexpected {rest:?}")),
            };
            Ok(Command::Price { pages, colour })
        }
        [other, ..] => Err(format!("unknown command '{other}'")),
    }
}

fn main() {
    for args in [&["price", "3", "--colour"][..], &["price", "x"], &["fax"], &[]] {
        println!("{:?}", parse(args));
    }
}
