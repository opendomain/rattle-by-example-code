fn main() {
    let some: Option<u8> = Some(3);
    let ok: Result<u8, &str> = some.ok_or("nothing");
    println!("{ok:?} {:?}", ok.ok());

    let failed: Result<u8, &str> = Err("broken");
    println!("{:?} {:?}", failed.ok(), failed.err());

    let many = vec![Some(1), None, Some(3)];
    println!("{:?}", many.iter().flatten().collect::<Vec<_>>());
    println!("{:?}", many.iter().copied().collect::<Option<Vec<u8>>>());
}
