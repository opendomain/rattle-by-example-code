trait Feed<Item> {
    fn feed(&mut self, item: Item);
}

#[derive(Debug, Default)]
struct Tray {
    sheets: u32,
    labels: Vec<String>,
}

impl Feed<u32> for Tray {
    fn feed(&mut self, sheets: u32) {
        self.sheets = self.sheets.saturating_add(sheets);
    }
}

impl Feed<&str> for Tray {
    fn feed(&mut self, label: &str) {
        self.labels.push(label.to_string());
    }
}

fn main() {
    let mut tray = Tray::default();
    tray.feed(50);
    tray.feed("glossy");
    println!("{tray:?}");
}
