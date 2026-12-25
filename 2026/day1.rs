use std::collections::{BinaryHeap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::cmp::Reverse;

fn input_reading() -> Result<HashMap<u16, usize>, Box<dyn std::error::Error>>
{
    let input_file = "./input_day_1.txt";
    let file = File::open(input_file)?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();

    // The hashmap will store the repeats
    // we know that all the inputs have 3 digits
    // SO we can preallocate 899 = (999 - 100) numbers
    let mut counts: HashMap<u16, usize> = HashMap::with_capacity(899);

    while reader.read_line(&mut line)? > 0 {
        // interpret type
        let current_number = line.trim().parse::<u16>().unwrap();
        // add to collection
        *counts.entry(current_number).or_insert(0) += 1;
        // clean buffer for next input
        line.clear();
    }

    Ok(counts)
}

fn part1(counts: HashMap<u16, usize>, top_n_repeats: usize) -> u64 {
    // 1. Wrap in parentheses for a tuple: (count, item)
    // 2. Populate the heap from the HashMap using .collect()
    let mut heap: BinaryHeap<(usize, u16)> = counts
        .into_iter()
        .map(|(item, count)| (count, item))
        .collect();

    let mut result: Vec<u16> = Vec::with_capacity(top_n_repeats);

    for _ in 0..top_n_repeats {
        if let Some((_, item)) = heap.pop() {
            result.push(item);
        } else {
            break;
        }
    }

    // println!("Vector result: {result:?}");
    let product: u64 = result.iter().map(|&x| x as u64).product();
    // println!("Answer: {product}");

    product
}

fn part2(counts: HashMap<u16, usize>, bot_n_repeats: usize) -> u64 {
    // just reverse the iterator lol
    // the reverse wrapper works as long as the collection
    // has a double iterator
    let mut reverse_heap: BinaryHeap<Reverse<(usize, u16)>> = counts
        .into_iter()
        .map(|(item, count)| Reverse((count, item))) // reverse order by count
        .collect();

    let mut result_part_two: Vec<u16> = Vec::with_capacity(bot_n_repeats);

    for _ in 0..bot_n_repeats {
        // unwrap the Reverse tuples
        if let Some(Reverse((_, item))) = reverse_heap.pop() {
            result_part_two.push(item);
        } else {
            break;
        }
    }

    let product_part_2: u64 = result_part_two.iter().map(|&x| x as u64).product();

        result_part_two.iter().map().product();
    // println!("Vector result: {result_part_two:?}");
    // println!("Answer: {product_part_2}");

    product_part_2
}



fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Error handling while reading, just in case of Windows :)
    let counts = input_reading()?;
    let result_part_1 = part1(counts.clone(),3);
    let result_part_2 = part2(counts.clone(),3);
    println!("Part 1 result: {result_part_1}");
    println!("Part 2 result: {result_part_2}");
    Ok(())
}
