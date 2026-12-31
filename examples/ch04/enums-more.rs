enum Command {
    Add { owner: &'static str, pages: u8 },
    Cancel(u32),
    Report,
}

impl Command {
    fn run(&self, queue: &mut Vec<(u32, &'static str, u8)>, next_id: &mut u32) -> String {
        match *self {
            Command::Add { owner, pages } => {
                let id = *next_id;
                *next_id += 1;
                queue.push((id, owner, pages));
                format!("added job {id}")
            }
            Command::Cancel(id) => match queue.iter().position(|job| job.0 == id) {
                Some(at) => {
                    queue.remove(at);
                    format!("cancelled {id}")
                }
                None => format!("no job {id}"),
            },
            Command::Report => format!("{queue:?}"),
        }
    }
}

fn main() {
    let mut queue = Vec::new();
    let mut next_id = 0;
    for command in [
        Command::Add { owner: "ada", pages: 3 },
        Command::Add { owner: "bo", pages: 1 },
        Command::Cancel(0),
        Command::Cancel(0),
        Command::Report,
    ] {
        println!("{}", command.run(&mut queue, &mut next_id));
    }
}
