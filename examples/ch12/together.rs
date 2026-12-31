//! Paper stock for a print shop.

pub mod stock {
    /// Sheets on the shelf. The field is private: all changes go through here.
    #[derive(Debug, Default)]
    pub struct Shelf {
        sheets: u32,
    }

    #[derive(Debug, PartialEq)]
    pub enum Short {
        ByThisMany(u32),
    }

    impl Shelf {
        pub fn add(&mut self, sheets: u32) {
            self.sheets = self.sheets.saturating_add(sheets);
        }

        /// Takes `sheets`, or takes nothing and says how many are missing.
        pub fn take(&mut self, sheets: u32) -> Result<(), Short> {
            match self.sheets.checked_sub(sheets) {
                Some(left) => {
                    self.sheets = left;
                    Ok(())
                }
                None => Err(Short::ByThisMany(sheets - self.sheets)),
            }
        }

        pub fn len(&self) -> u32 {
            self.sheets
        }
    }
}

#[cfg(test)]
mod tests {
    use super::stock::*;

    #[test]
    fn a_refusal_changes_nothing() {
        let mut shelf = Shelf::default();
        shelf.add(10);
        assert_eq!(shelf.take(11), Err(Short::ByThisMany(1)));
        assert_eq!(shelf.len(), 10);
    }

    #[test]
    fn taking_everything_leaves_nothing() {
        let mut shelf = Shelf::default();
        shelf.add(10);
        assert_eq!(shelf.take(10), Ok(()));
        assert_eq!(shelf.len(), 0);
    }
}

fn main() {
    let mut shelf = stock::Shelf::default();
    shelf.add(500);
    println!("{:?}", shelf.take(200));
    println!("{:?}", shelf.take(400));
    println!("{}", shelf.len());
}
