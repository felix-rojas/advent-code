use std::fs;

/* This problem can be solved as a DFA
• Q (States)  : r,o,y,g,b,v
• Σ (Alphabet): r,o,y,g,b,v
• q₀ (Start / initial state): Any of Σ
• F (Accept / final states): Whenever the DFA reaches a newline
• δ (Transition functions): The set of pairs composed by Σ × Σ
    {(r,r), (r,o), (o,r), ...} each one of these tuples has a value of "traveled distance"
For a total number of |Σ|² transitions (36)
*/

const ALPHABET : &str = "roygbv";
const ALPHABET_SIZE: usize = 6;

const LOOKUP: [Option<u8>; 128] = {
    let mut table = [None; 128];
    let bytes = ALPHABET.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        table[bytes[i] as usize] = Some(i as u8);
        i += 1;
    }
    table
};

const fn char_to_index(c: char) -> Option<u8> {
    if (c as u32) < 128 {
        LOOKUP[c as usize]
    } else {
        None
    }
}

// Precomputed matrix will grow quadratically in space
// it's fine for small alphabets like this though

// Precomputes the distance of each letter in the alphabet
const fn cartesian_product_alphabet() -> [[u8; ALPHABET_SIZE]; ALPHABET_SIZE] {
    let mut grid = [[0u8; ALPHABET_SIZE]; ALPHABET_SIZE];

    let mut index = 0;
    while index < ALPHABET_SIZE {
        let mut index_2 = 0;
        while index_2 < ALPHABET_SIZE {
            grid[index][index_2] = (((index_2 + ALPHABET_SIZE - index - 1) % ALPHABET_SIZE) + 1) as u8;
            index_2 += 1;
        }
        index += 1;
    }
    return grid;
}
const GRID: [[u8; ALPHABET_SIZE]; ALPHABET_SIZE] = cartesian_product_alphabet();

fn print_matrix<const R: usize, const C: usize>(grid: &[[u8; C]; R]) {
    for row in grid {
        for &val in row {
            print!("{:>1} ", val);
        }
        println!();
    }
}

fn part1(instructions: &str) -> u64 {
    let mut jump_count: u64 = 0;
    let mut current_position: u64 = 0;

    for (position_number, instruction) in instructions.chars().enumerate() {
        let index_equivalent = char_to_index(instruction)
            .expect("Character is not in LOOKUP table");

        current_position = jump_count % ALPHABET_SIZE as u64;
        let distance = GRID[current_position as usize][index_equivalent as usize];
        jump_count += distance as u64;
        //println!("{position_number} : {index_equivalent}");
    }
    jump_count
}

/** For part 2 we need to maximize distance in the instructions

Since the representation matrix ends up like this

       0 1 2 3 4 5
       r o y g b v
   ---------------
0  r   6 1 2 3 4 5
1  o   5 6 1 2 3 4
2  y   4 5 6 1 2 3
3  g   3 4 5 6 1 2
4  b   2 3 4 5 6 1
5  v   1 2 3 4 5 6

We know the largest distances are between pairs of themselves

The second diagonal composed of 5's, from top to bottom
{(r,v), (o,r), (y,o), (g,y), (b,g), (v,b)}

This tells us the order to follow if we sort it by connection as such:
{(r,v), (v,b), (b,g), (g,y), (y,o), (o,r)}
r -> v -> b -> g -> y -> o

*/

const fn get_ordered_diagonal_bytes(k: isize) -> [u8; ALPHABET_SIZE] {
    let n = ALPHABET_SIZE as isize;
    let bytes = ALPHABET.as_bytes();
    let mut result = [0u8; ALPHABET_SIZE];

    let mut current_idx: usize = 0;
    let mut i = 0;

    // `while` loops are required in `const fn` since `for` loops use traits
    while i < ALPHABET_SIZE {
        result[i] = bytes[current_idx];
        current_idx = (current_idx as isize - k).rem_euclid(n) as usize;
        i += 1;
    }

    result
}


const ORDERED_BYTES: [u8; ALPHABET_SIZE] = get_ordered_diagonal_bytes(1);
const ORDERED_STR: &str = match std::str::from_utf8(&ORDERED_BYTES) {
    Ok(s) => s,
    Err(_) => panic!("Invalid UTF-8 in ALPHABET"),
};

/// Sorts input text according to the order in ORDERED_STR.
fn rearrange_by_order(text: &str) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    chars.sort_by_key(|&c| rank(c as u8));
    chars.into_iter().collect()
}

// Returns the priority rank (0..ALPHABET_SIZE) of a byte in ORDERED_STR
fn rank(b: u8) -> usize {
    ORDERED_BYTES
        .iter()
        .position(|&x| x == b)
        .unwrap_or(ALPHABET_SIZE)
}

fn main() {
    let input_file = "./input_day_2.txt";
    let contents = fs::read_to_string(input_file)
        .expect("Should have been able to read the file");
    let answer_part_1 : u64 = part1(&contents);
    let arranged_instructions = rearrange_by_order(&contents);
    let answer_part_2 : u64 = part1(&arranged_instructions);
    println!("Answers");
    println!("{answer_part_1}");
    println!("{answer_part_2}");

    println!("\n\nHelpful info");
    println!("Matrix grid");
    print_matrix(&GRID);
    println!("Largest pairs from top to bot");
    println!("{}", ORDERED_STR);
}
