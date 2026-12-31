struct Spool(u32);

impl Drop for Spool {
    fn drop(&mut self) {
        println!("spool {} cleared", self.0);
    }
}

fn main() {
    let a = Spool(1);
    let _b = Spool(2);
    drop(a); // release early
    println!("done");
}
