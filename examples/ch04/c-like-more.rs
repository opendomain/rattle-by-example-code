#[derive(Debug, Clone, Copy)]
enum Status {
    Ok = 200,
    Missing = 404,
    Broken = 500,
}

impl TryFrom<u16> for Status {
    type Error = u16;
    fn try_from(code: u16) -> Result<Self, u16> {
        match code {
            200 => Ok(Status::Ok),
            404 => Ok(Status::Missing),
            500 => Ok(Status::Broken),
            other => Err(other),
        }
    }
}

fn main() {
    for code in [200, 404, 418] {
        match Status::try_from(code) {
            Ok(status) => println!("{status:?} = {}", status as u16),
            Err(unknown) => println!("unknown code {unknown}"),
        }
    }
    println!("{}", Status::Broken as u16);
}
