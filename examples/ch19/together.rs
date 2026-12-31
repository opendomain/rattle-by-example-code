use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::rc::Rc;

#[derive(Debug)]
struct Item {
    name: Rc<str>, // shared with the history, so never copied
    stock: u32,
    tags: BTreeSet<&'static str>,
}

#[derive(Default)]
struct Inventory {
    items: BTreeMap<Rc<str>, Item>,
    history: VecDeque<(Rc<str>, i64)>,
}

impl Inventory {
    const HISTORY: usize = 4;

    fn add(&mut self, name: &str, stock: u32, tags: &[&'static str]) {
        let name: Rc<str> = name.into();
        let item = self.items.entry(Rc::clone(&name)).or_insert_with(|| Item {
            name: Rc::clone(&name),
            stock: 0,
            tags: BTreeSet::new(),
        });
        item.stock = item.stock.saturating_add(stock);
        item.tags.extend(tags);
        self.note(name, i64::from(stock));
    }

    fn sell(&mut self, name: &str, count: u32) -> Option<u32> {
        let item = self.items.get_mut(name)?;
        item.stock = item.stock.checked_sub(count)?;
        let (shared, left) = (Rc::clone(&item.name), item.stock);
        self.note(shared, -i64::from(count));
        Some(left)
    }

    fn note(&mut self, name: Rc<str>, change: i64) {
        if self.history.len() == Self::HISTORY {
            self.history.pop_front(); // keep only the latest
        }
        self.history.push_back((name, change));
    }

    fn tagged<'a>(&'a self, tag: &'a str) -> impl Iterator<Item = &'a str> {
        self.items
            .values()
            .filter(move |i| i.tags.contains(tag))
            .map(|i| &*i.name)
    }
}

fn main() {
    let mut inventory = Inventory::default();
    inventory.add("A4 white", 500, &["paper"]);
    inventory.add("A3 white", 100, &["paper", "large"]);
    inventory.add("cyan toner", 2, &["ink"]);
    inventory.add("A4 white", 250, &["recycled"]);

    println!("{:?}", inventory.sell("A4 white", 100));
    println!("{:?}", inventory.sell("cyan toner", 3));
    println!("{:?}", inventory.sell("glitter", 1));
    println!("{:?}", inventory.tagged("paper").collect::<Vec<_>>());
    for (name, change) in &inventory.history {
        println!("{change:+5} {name}");
    }
}
