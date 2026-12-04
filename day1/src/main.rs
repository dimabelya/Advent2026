use std::collections::HashMap;
use std::fs;

fn main() {
    let text = fs::read_to_string("input.txt").expect("failed to read input file");
    let mut counts: HashMap<u32, u32> = HashMap::new();

    for line in text.lines() {
        let n: u32 = line.trim().parse().expect("not a number");
        let count = counts.entry(n).or_insert(0);
        *count += 1;
    }

    let mut pairs: Vec<(u32, u32)> = counts.into_iter().collect();
    pairs.sort_by_key(|&(_, count)| count);
    let mut product: u64 = 1;

    // most common:
    //   for (n, count) in pairs.iter().rev().take(3) {
    // least common:
    for (n, count) in pairs.iter().take(3) {
        println!("number: {n}, count: {count}");
        product *= *n as u64;
    }
    println!("product: {product}");
}
