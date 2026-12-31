use std::num::ParseIntError;

fn copies(field: Option<&str>) -> Result<Option<u32>, ParseIntError> {
    field.map(|text| text.parse::<u32>()).transpose()
}

fn main() {
    println!("{:?}", copies(None));
    println!("{:?}", copies(Some("3")));
    println!("{}", copies(Some("x")).is_err());
    let back: Option<Result<u32, ParseIntError>> = copies(Some("8")).transpose();
    println!("{back:?}");
}
