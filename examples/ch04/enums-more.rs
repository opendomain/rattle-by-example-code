enum Command {
    Add { owner: &'static str, pages: u8 },
    Cancel(u32),
    Report,
}

impl Command {
    fn run(&self, queue: &mut Vec<(&'static str, u8)>) -> String {
        match *self {
            Command::Add { owner, pages } => {
                queue.push((owner, pages));
                format!("added job {}", queue.len() - 1)
            }
            Command::Cancel(id) if (id as usize) < queue.len() => {
                queue.remove(id as usize);
                format!("cancelled {id}")
            }
            Command::Cancel(id) => format!("no job {id}"),
            Command::Report => format!("{queue:?}"),
        }
    }
}

fn main() {
    let mut queue = Vec::new();
    for command in [
        Command::Add { owner: "ada", pages: 3 },
        Command::Add { owner: "bo", pages: 1 },
        Command::Cancel(0),
        Command::Cancel(9),
        Command::Report,
    ] {
        println!("{}", command.run(&mut queue));
    }
}
