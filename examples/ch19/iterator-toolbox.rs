use std::collections::HashMap;

fn main() {
    let sales = [("mon", 12), ("tue", 0), ("wed", 30), ("thu", 7), ("fri", 30)];

    let total: u32 = sales.iter().map(|s| s.1).sum();
    let busiest = sales.iter().max_by_key(|s| s.1);
    let first_quiet = sales.iter().find(|s| s.1 == 0).map(|s| s.0);
    let position = sales.iter().position(|s| s.0 == "wed");
    let (open, closed): (Vec<_>, Vec<_>) = sales.into_iter().partition(|s| s.1 > 0);
    println!("{total} {busiest:?} {first_quiet:?} {position:?}");
    println!("{} open, {} closed", open.len(), closed.len());

    let running: Vec<u32> = sales
        .iter()
        .scan(0, |sum, s| {
            *sum += s.1;
            Some(*sum)
        })
        .collect();
    println!("{running:?}");

    for pair in sales.windows(2) {
        if pair[1].1 > pair[0].1 {
            print!("{}>{} ", pair[1].0, pair[0].0);
        }
    }
    println!();
    println!("{:?}", sales.chunks(2).map(<[_]>::len).collect::<Vec<_>>());

    let mut by_count: HashMap<u32, Vec<&str>> = HashMap::new();
    for (day, n) in sales {
        by_count.entry(n).or_default().push(day);
    }
    println!("{:?}", by_count.get(&30));

    let mut sorted = sales.to_vec();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    println!("{:?}", &sorted[..3]);
    println!("{}", sales.iter().any(|s| s.1 > 25) && !sales.iter().all(|s| s.1 > 0));
}
