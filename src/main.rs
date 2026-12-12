use std::env;

mod day1;
mod day2;
mod day3;

fn main() {
    let args: Vec<String> = env::args().collect();

    for arg in &args{
        println!("{}", arg);
    }

    if args.len() != 2
    {
        println!("To run a day, pass a number to the command line args");
        return;
    }

    match args[1].as_str()
    {
        "1" => {
            println!("Running day 1");
            day1::run(include_str!("day1_input.txt"));
        }
        "2" => {
            println!("Running day 2");
            day2::run(include_str!("day2_input.txt"));
        }
        "3" => {
            println!("Running day 3");
            day3::run(include_str!("day3_input.txt"));
        }

        _ => {
            println!("To run a day, pass a number to the command line args");
        }
    }
}
