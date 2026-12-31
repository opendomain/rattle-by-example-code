#[derive(Debug, Clone, Copy, PartialEq)]
enum State {
    Idle,
    Printing { left: u32 },
    Jammed { left: u32 },
    Off,
}

#[derive(Debug, Clone, Copy)]
enum Event {
    Start(u32),
    Tick,
    Jam,
    Clear,
    Power,
}

fn next(state: State, event: Event) -> State {
    use Event::*;
    use State::*;
    match (state, event) {
        (Off, Power) => Idle,
        (Off, _) => Off,
        (_, Power) => Off,
        (Idle, Start(0)) => Idle,
        (Idle, Start(pages)) => Printing { left: pages },
        (Printing { left: 1 }, Tick) => Idle,
        (Printing { left }, Tick) => Printing { left: left - 1 },
        (Printing { left }, Jam) => Jammed { left },
        (Jammed { left }, Clear) => Printing { left },
        (unchanged, _) => unchanged,
    }
}

fn main() {
    use Event::*;
    let events = [Tick, Power, Start(3), Tick, Jam, Tick, Clear, Tick, Tick, Start(0), Power];
    let mut state = State::Off;
    for (number, event) in events.into_iter().enumerate() {
        let after = next(state, event);
        if after == state {
            println!("{number:2} {event:?}: ignored");
        } else {
            println!("{number:2} {event:?}: {after:?}");
        }
        state = after;
    }
    let left = loop {
        match state {
            State::Printing { left } | State::Jammed { left } => break left,
            State::Idle | State::Off => break 0,
        }
    };
    println!("pages left: {left}");
}
