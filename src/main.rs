mod day1;
mod day2;

fn main() {
    println!("Running day 1");
    day1::run(include_str!("day1_input.txt"));

    println!("Running day 2");
    day2::run(include_str!("day2_input.txt"));
}
