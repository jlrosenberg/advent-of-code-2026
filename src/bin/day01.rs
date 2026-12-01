use std::collections::HashMap;
use std::fs;
use std::cmp::Reverse;


const INPUT_FILE_NAME: &str = "day01.txt";

//  -> std::str::Split<'_, char>
fn get_input_iter() -> impl Iterator<Item = String>{
    let contents = fs::read_to_string(format!("inputs/{INPUT_FILE_NAME}"))
    .expect("Unable to read file");

    let inputs = contents.split('\n').map(str::to_owned).collect::<Vec<String>>().into_iter().to_owned();
    return inputs;
}

fn main() {
    println!("Hello, world!");

    let mut result_map: HashMap<String, i128> = HashMap::new();

    let mut count_id = |id: String| {
        if !result_map.contains_key(&id) {
            result_map.insert(id.to_string(), 0);
        }

        result_map.insert(id.to_string(), result_map.get(&id).unwrap() + 1);
    };

    let iter = get_input_iter().for_each(count_id);


    let mut sorted_results = result_map.iter().map(|p: (&String, &i128)| {(p.0.parse::<i64>().expect("could not parse ID to int"), p.1)}).collect::<Vec<_>>();
    
    sorted_results.sort_by_key(|x| Reverse(x.1) );

    println!("{:#?}", sorted_results);

    let solution: i128 = (sorted_results.get(0).unwrap().0 * sorted_results.get(1).unwrap().0 * sorted_results.get(2).unwrap().0).into();

    println!("{}", solution);
    
    println!("2nd Solution");

    sorted_results.reverse();

    let solution2: i128 = (sorted_results.get(0).unwrap().0 * sorted_results.get(1).unwrap().0 * sorted_results.get(2).unwrap().0).into();

        println!("{}", solution2);

} 