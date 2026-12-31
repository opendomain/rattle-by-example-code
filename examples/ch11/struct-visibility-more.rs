mod seats {
    pub struct Room {
        pub name: &'static str,
        taken: u8,
        size: u8,
    }

    impl Room {
        pub fn new(name: &'static str, size: u8) -> Room {
            Room { name, taken: 0, size }
        }
        pub fn take(&mut self) -> bool {
            let free = self.taken < self.size;
            if free {
                self.taken += 1;
            }
            free
        }
        pub fn free(&self) -> u8 {
            self.size - self.taken // safe: `taken` never passes `size`
        }
    }
}

fn main() {
    let mut room = seats::Room::new("studio", 2);
    println!("{} {} {}", room.take(), room.take(), room.take());
    println!("{} has {} free", room.name, room.free());
}
