use  regex::Regex;

pub fn run(input: &str)
{
    let re = Regex::new(r"[a-zA-Z]+");

    let sanitised_input = re.expect("fucking hope it works").find(input).unwrap().as_str();

    const NUM_CHARS: usize = 6;
    const BUFFER: [char; NUM_CHARS] = ['r', 'o', 'y', 'g', 'b', 'v'];
    
    let mut buffer_index: usize = 0;

    let mut length = 0;

    for i in sanitised_input.chars() {
        loop {
            let buffer_pos = {buffer_index += 1; buffer_index} % NUM_CHARS;
            let char_in_buffer = BUFFER[buffer_pos];

            //println!("input char = {0}, buffer position = {1}, char = {2}", i, buffer_pos, char_in_buffer);

            length += 1;
            //println!("Iterating length {0}", length);

            if i == char_in_buffer
            {
                //println!("Found {0} in {1}", i, char_in_buffer);
                break;
            }
        }
    }

    println!("Length for  input: {0} = {1}", input, length);
}
