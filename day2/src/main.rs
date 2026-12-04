use std::fs;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn color_to_index(c: char) -> u32 {
    COLORS.iter().position(|&x| x == c).expect("no such color") as u32
}

fn index_to_color(n: u32) -> char {
    COLORS[(n % 6) as usize]
}

fn next_color(c: char) -> char {
    let next_index: u32 = color_to_index(c) + 1;
    index_to_color(next_index)
}

fn day2_part1() {
    let mut current_color = 'r';
    let mut steps = 0;
    let text = fs::read_to_string("input.txt").expect("failed to read input file");

    for c in text.trim().chars() {
        loop {
            current_color = next_color(current_color);
            steps += 1;
            if current_color == c {
                break;
            }
        }
    }
    println!("total: {steps}");
}

fn main() {
    //day2_part1();
    // part2 - just sort the input
    let text = fs::read_to_string("input.txt").expect("failed to read input file");
    let mut v = vec![];
    for c in text.trim().chars() {
        v.push(color_to_index(c));
    }
    v.sort();

    let s: String = v.iter().map(|&n| index_to_color(n)).collect();

    println!("{s}");
}
