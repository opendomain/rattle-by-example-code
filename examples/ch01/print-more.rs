fn main() {
    let width = 8;
    let digits = 3;
    let third = 1.0 / 3.0;
    println!("[{third:width$.digits$}]");
    println!("[{:*^width$}]", "mid");
    println!("[{:->width$}]", 42);
    println!("[{:+}] [{:+}]", 5, -5);
    println!("[{:#x}] [{:#010b}] [{:#o}]", 255, 5u8, 64);
    println!("[{{}}] braces are doubled to print them");

    // A receipt lines up when every row uses the same widths.
    let rows = [("poster", 2, 250), ("flyer", 100, 12), ("badge", 10, 80)];
    println!("{:<8}{:>5}{:>8}", "item", "qty", "cents");
    for (item, qty, cents) in rows {
        println!("{item:<8}{qty:>5}{:>8}", qty * cents);
    }
}
