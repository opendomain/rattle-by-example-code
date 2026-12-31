fn main() {
    let mut tries = 0;
    let answer = loop {
        tries += 1;
        if tries == 3 {
            break tries * 10; // `loop` can return a value
        }
    };
    'shelves: for shelf in 0..3 {
        for slot in 0..3 {
            if shelf + slot == 3 {
                println!("found {shelf},{slot}");
                break 'shelves;
            }
        }
    }
    println!("{answer}");
}
