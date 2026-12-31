struct Desk {
    drafts: Vec<String>,
}

fn length(text: &String) -> usize {
    text.len() // only looks, so it borrows
}

fn make_title(n: usize) -> String {
    format!("draft {n}") // return the value, not a reference to it
}

impl Desk {
    fn repeat_first(&mut self) {
        // Holding `&self.drafts[0]` across the push would be refused.
        if let Some(first) = self.drafts.first().cloned() {
            self.drafts.push(first);
        }
    }

    fn take_last(&mut self) -> Option<String> {
        self.drafts.pop() // removes it, so it can be handed out
    }

    fn take_first(&mut self) -> Option<String> {
        self.drafts.first_mut().map(std::mem::take)
    }
}

fn main() {
    let title = make_title(1);
    println!("{} {title}", length(&title)); // still ours

    let mut desk = Desk { drafts: vec![title, make_title(2)] };
    desk.repeat_first();
    println!("{:?}", desk.drafts);
    println!("{:?}", desk.take_last());
    println!("{:?}", desk.take_first());
    println!("{:?}", desk.drafts);
}
