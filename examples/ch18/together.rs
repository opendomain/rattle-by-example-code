use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum Reason {
    Fields(usize),
    Number(ParseIntError),
    Range(u32),
    Repeated(u32),
}

#[derive(Debug)]
struct Rejected {
    line: usize,
    reason: Reason,
}

impl fmt::Display for Rejected {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: ", self.line)?;
        match &self.reason {
            Reason::Fields(n) => write!(f, "expected 2 fields, found {n}"),
            Reason::Number(_) => write!(f, "not a number"),
            Reason::Range(n) => write!(f, "{n} pages is out of range"),
            Reason::Repeated(id) => write!(f, "job {id} appears twice"),
        }
    }
}

impl Error for Rejected {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match &self.reason {
            Reason::Number(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ParseIntError> for Reason {
    fn from(e: ParseIntError) -> Self {
        Reason::Number(e)
    }
}

#[derive(Debug)]
struct Job {
    id: u32,
    pages: u8,
}

fn parse(line: &str, seen: &[Job]) -> Result<Job, Reason> {
    let fields: Vec<&str> = line.split(',').map(str::trim).collect();
    let [id, pages] = fields[..] else {
        return Err(Reason::Fields(fields.len()));
    };
    let id: u32 = id.parse()?;
    let pages: u32 = pages.parse()?;
    if seen.iter().any(|j| j.id == id) {
        return Err(Reason::Repeated(id));
    }
    match u8::try_from(pages) {
        Ok(pages @ 1..) => Ok(Job { id, pages }),
        _ => Err(Reason::Range(pages)),
    }
}

fn import(text: &str) -> (Vec<Job>, Vec<Rejected>) {
    let mut jobs = Vec::new();
    let mut rejected = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        match parse(line, &jobs) {
            Ok(job) => jobs.push(job),
            Err(reason) => rejected.push(Rejected { line: index + 1, reason }),
        }
    }
    (jobs, rejected)
}

fn main() -> Result<(), Box<dyn Error>> {
    let text = "1, 12\n2,0\n\nx,3\n1,4\n3,300\n4,5,6\n5, 2";
    let (jobs, rejected) = import(text);
    for job in &jobs {
        println!("accepted job {} ({} pages)", job.id, job.pages);
    }
    for problem in &rejected {
        println!("{problem}");
        if let Some(cause) = problem.source() {
            println!("  because {cause}");
        }
    }
    let pages: u32 = "0".parse()?; // `?` in main: a failure would end the program
    println!("{} accepted, {} rejected, {pages}", jobs.len(), rejected.len());
    Ok(())
}
