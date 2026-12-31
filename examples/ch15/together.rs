#[derive(Debug)]
struct Camera {
    serial: u32,
}

impl Drop for Camera {
    fn drop(&mut self) {
        println!("camera {} scrapped", self.serial);
    }
}

#[derive(Default)]
struct Cupboard {
    shelf: Vec<Camera>,
}

struct Loan {
    to: &'static str,
    camera: Camera, // the loan owns the camera while it is out
}

impl Cupboard {
    fn lend(&mut self, to: &'static str) -> Option<Loan> {
        let camera = self.shelf.pop()?;
        Some(Loan { to, camera })
    }

    fn take_back(&mut self, loan: Loan) {
        println!("{} returned camera {}", loan.to, loan.camera.serial);
        self.shelf.push(loan.camera);
    }

    fn inspect(&self) -> impl Iterator<Item = &Camera> {
        self.shelf.iter()
    }
}

fn main() {
    let mut cupboard = Cupboard::default();
    cupboard.shelf.push(Camera { serial: 1 });
    cupboard.shelf.push(Camera { serial: 2 });

    let ada = cupboard.lend("ada").expect("two on the shelf");
    let bo = cupboard.lend("bo").expect("one on the shelf");
    println!("{}", cupboard.lend("cy").is_none());

    cupboard.take_back(ada);
    // cupboard.take_back(ada); // error[E0382]: a camera cannot come back twice
    println!("on the shelf: {:?}", cupboard.inspect().collect::<Vec<_>>());

    drop(bo); // the loan is destroyed, and the camera with it
    println!("closing");
}
