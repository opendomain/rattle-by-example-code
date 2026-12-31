struct Timer(&'static str);

impl Drop for Timer {
    fn drop(&mut self) {
        println!("{} finished", self.0);
    }
}

fn work(fail: bool) -> Result<(), &'static str> {
    let _timer = Timer("work");
    if fail {
        return Err("early exit"); // the timer is still dropped
    }
    println!("working");
    Ok(())
}

fn main() {
    println!("{:?}", work(false));
    println!("{:?}", work(true));
    let _ = Timer("underscore"); // `_` binds nothing: dropped at once
    let _keep = Timer("named"); // lives to the end of `main`
    println!("end of main");
}
