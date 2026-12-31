struct Door(&'static str);

impl Drop for Door {
    fn drop(&mut self) {
        println!("closing {}", self.0);
    }
}

fn main() {
    let _front = Door("front");
    {
        let _back = Door("back");
        println!("inside");
    }
    println!("leaving");
}
