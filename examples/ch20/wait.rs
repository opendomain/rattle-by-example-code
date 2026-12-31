use std::process::Command;

fn main() -> std::io::Result<()> {
    let mut child = Command::new("sleep").arg("0.05").spawn()?;
    println!("started");
    let status = child.wait()?;
    println!("finished: {}", status.success());

    let failed = Command::new("sh").args(["-c", "exit 3"]).status()?;
    println!("{:?}", failed.code());

    let output = Command::new("echo").arg("two  spaces & no shell").output()?;
    print!("{}", String::from_utf8_lossy(&output.stdout));
    Ok(())
}
