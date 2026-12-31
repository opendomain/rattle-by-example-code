enum Event {
    Offline,
    Printed(u8),
    Refused { reason: &'static str },
}

fn describe(event: &Event) -> String {
    match event {
        Event::Offline => "printer offline".to_string(),
        Event::Printed(pages) => format!("{pages} pages"),
        Event::Refused { reason } => format!("refused: {reason}"),
    }
}

fn main() {
    for event in [Event::Offline, Event::Printed(2), Event::Refused { reason: "no credit" }] {
        println!("{}", describe(&event));
    }
}
