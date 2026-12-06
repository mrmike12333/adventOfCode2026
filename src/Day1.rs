struct ContainerCount{
    id: u32,
    count: u32,
}

pub fn run(input: &str){

    let split = input.split('\n');
    let mut input_array: Vec<u32> = Vec::new();

    for value in split {
        let result = value.parse::<u32>();
        
        if let Ok(number) = result {
            input_array.push(number);
        }
    }

    let mut container_dist: Vec<ContainerCount> = Vec::new();

    for id in input_array{
        let mut id_exists: bool = false;

        for dist in &mut container_dist{
            if dist.id == id{
                id_exists = true;

                // iterate count
                dist.count += 1;

                println!("Iterating {0} to count {1}", dist.id, dist.count);

                break;
            } 
        }

        if !id_exists {
            let new_id = ContainerCount{
                id: id,
                count: 1 
            };

            println!("Adding id: {id}");

            container_dist.push(new_id);
        }
    }

    // Day 1 part 1:
    // container_dist.sort_by(|a, b| b.count.cmp(&a.count));
    // Day 1 part 2:
    container_dist.sort_by(|a, b| a.count.cmp(&b.count));

    for container in &container_dist{
        println!("id: {0}, count: {1}", container.id, container.count);
    }

    let result = container_dist[0].id * container_dist[1].id * container_dist[2].id;

    println!("Result = {0}", result);
}
