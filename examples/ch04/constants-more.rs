const SIZES: [(&str, u32); 3] = [("A3", 420), ("A4", 297), ("A5", 210)];
const LONGEST: u32 = {
    let mut best = 0;
    let mut i = 0;
    while i < SIZES.len() {
        // `for` is not allowed in a constant
        if SIZES[i].1 > best {
            best = SIZES[i].1;
        }
        i += 1;
    }
    best
};
const _: () = assert!(LONGEST == 420); // checked while compiling

static BANNER: [u8; 4] = *b"SHOP";

fn main() {
    println!("{LONGEST} {}", BANNER.len());
    for (name, mm) in SIZES {
        println!("{name}: {mm} mm");
    }
}
