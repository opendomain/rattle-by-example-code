mod library {
    #[non_exhaustive]
    #[derive(Debug)]
    pub enum Paper {
        A4,
        A3,
    }

    #[derive(Debug)]
    pub struct Job {
        pub title: String,
        pages: u32,
    }

    impl Job {
        pub fn new(title: impl Into<String>, pages: u32) -> Option<Job> {
            (pages > 0).then(|| Job { title: title.into(), pages })
        }
        pub fn pages(&self) -> u32 {
            self.pages
        }
        pub(crate) fn audit(&self) -> String {
            format!("{}:{}", self.title, self.pages)
        }
    }
}

use library::{Job, Paper};

fn main() {
    let Some(mut job) = Job::new("menus", 4) else { return };
    job.title.push_str(" (rush)");
    println!("{} {}", job.title, job.pages());
    println!("{}", job.audit());
    println!("{:?} {:?}", Paper::A4, Paper::A3);
    println!("{}", Job::new("empty", 0).is_none());
}
