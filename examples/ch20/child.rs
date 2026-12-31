use std::io::Write;
use std::process::{Command, Stdio};

fn main() -> std::io::Result<()> {
    let mut child = Command::new("sort")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child.stdin.take().expect("piped").write_all(b"flyer\nbadge\n")?; // then closed
    let output = child.wait_with_output()?; // wait, so no zombie is left
    print!("{}", String::from_utf8_lossy(&output.stdout));
    println!("{}", output.status.success());
    Ok(())
}
