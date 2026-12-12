// Row and col are the top left hand corner of the filter placement over the input.
// NOTE: This assumes that everything is square.
fn run_conv(filter: &Vec<Vec<u32>>, input:&Vec<Vec<u32>>, row: usize, col: usize) -> u32
{
    let filter_length: usize = filter.len();

    let mut convolution_result: u32 = 0;

    for filter_row in 0..filter_length
    {
        for filter_col in 0..filter_length
        {
            convolution_result += filter[filter_row][filter_col] * input[row + filter_row][col + filter_col];
        }
    }

    convolution_result
}

fn build_filter(filter_size : usize, rotation: usize) -> Vec<Vec<u32>>
{
    let mut filter : Vec<Vec<u32>> = Vec::with_capacity(filter_size);

    for _row in 0..filter_size
    {
        let mut current_row : Vec<u32> = Vec::with_capacity(filter_size);

        for _col in 0..filter_size
        {
            current_row.push(0);
        }

        filter.push(current_row);
    }

    // Apply all corners
    filter[0][rotation] = 1; // top left
    filter[rotation][filter_size - 1] = 1; // top right
    filter[filter_size - 1 - rotation][0] = 1; // bottom left
    filter[filter_size - 1][filter_size - 1 - rotation] = 1; // bottom right

    filter
}

fn print_multi_vec(vec_to_print: &Vec<Vec<u32>>)
{
    for row in vec_to_print
    {
        for col in row
        {
            print!("{}", col);
        }
        print!("\n");
    }
}

pub fn run(input: &str)
{
    // First pull out dimensions from input.
    const ONE: char = '#';
    const ZERO: char = '.';
    const NEW_LINE: char = '\n';

    let mut input_numeric: Vec<Vec<u32>> = Vec::new();

    let mut current_row: Vec<u32> = Vec::new();
    
    // Rework into the ones and zero vector
    for i in input.chars()
    {
        if i == ONE{
            current_row.push(1);
        }

        else if i == ZERO
        {
            current_row.push(0);
        }

        else if i == NEW_LINE
        {
            input_numeric.push(current_row);

            current_row = Vec::new();
        }
    }

    input_numeric.push(current_row);

    println!("For input:");

    print_multi_vec(&input_numeric);

    let max_dim : usize = input_numeric.len();

    println!("Max dim = {}", max_dim);

    let mut current_dim : usize = max_dim;

    let mut num_squares : u32 = 0;

    while current_dim >= 2
    {
        // NOTE: Set to 0 for part 1 answer
        let max_rotations = current_dim - 1;

        for rotation in 0..max_rotations
        {
            println!("Running rotation {} with filter size {}", rotation, current_dim);
            
            let filter: Vec<Vec<u32>> = build_filter(current_dim, rotation);

            // println!("Filter for dim = {} with rotation {}", current_dim, rotation);
            // print_multi_vec(&filter);

            // Run filter over input grid
            let max_position = max_dim - current_dim;
            for row in 0..=max_position
            {
                for col in 0..=max_position
                {
                    let conv_result = run_conv(&filter, &input_numeric, row, col);

                    // println!("Conv result for filter size {} at row {}, col {} = {}", current_dim,
                    //          row, col, conv_result);

                    if conv_result == 4
                    {
                        // Square found!
                        num_squares += 1;
                    }
                }
            }
        }

        current_dim -= 1;
    }

    println!("num squares = {}", num_squares);
}
