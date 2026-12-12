mod day1;
mod day2;
mod day3;

fn main() {
    println!("Running day 1");
    day1::run(include_str!("day1_input.txt"));

    println!("Running day 2");
    day2::run(include_str!("day2_input.txt"));

    // TODO: Make these selectable, this takes forever
    println!("Running day 3");
    day3::run(include_str!("day3_input.txt"));
}
