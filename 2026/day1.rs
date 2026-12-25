use std::collections::{BinaryHeap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::cmp::Reverse;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input_file = "./input_day_1.txt";
    let file = File::open(input_file)?;
    let mut reader = BufReader::new(file);
    let mut line = String::new();

    // The hashmap will store the repeats
    // we know that all the inputs have 3 digits
    // SO we can preallocate 899 = (999 - 100) numbers
    let mut counts: HashMap<u16, usize> = HashMap::with_capacity(899);

    while reader.read_line(&mut line)? > 0 {
        let current_number = line.trim().parse::<u16>().unwrap();
        *counts.entry(current_number).or_insert(0) += 1;
        line.clear();
    }

    // 1. Wrap in parentheses for a tuple: (count, item)
    // 2. Populate the heap from the HashMap using .collect()
    let mut heap: BinaryHeap<(usize, u16)> = counts.clone()
        .into_iter()
        .map(|(item, count)| (count, item))
        .collect();

    let mut result: Vec<u16> = Vec::with_capacity(3);

    for _ in 0..3 {
        if let Some((_, item)) = heap.pop() {
            result.push(item);
        } else {
            break;
        }
    }

    println!("Vector result: {result:?}");
    let product: u64 = result.iter().map(|&x| x as u64).product();
    println!("Answer: {product}");

    // For the second part, we can just reverse the iterator lol
    // 1. Wrap in parentheses for a tuple: (count, item)
    // 2. Populate the heap from the HashMap using .collect()
    let mut reverse_heap: BinaryHeap<Reverse<(usize, u16)>> = counts
        .clone()
        .into_iter()
        .map(|(item, count)| Reverse((count, item)))
        .collect();

    let mut result_part_two: Vec<u16> = Vec::with_capacity(3);

    for _ in 0..3 {
        if let Some(Reverse((_, item))) = reverse_heap.pop() {
            result_part_two.push(item);
        } else {
            break;
        }
    }

    println!("Vector result: {result_part_two:?}");
    let product_part_2: u64 = result_part_two.iter().map(|&x| x as u64).product();
    println!("Answer: {product_part_2}");
    Ok(())
}
