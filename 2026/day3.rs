use std::fs;
use std::io;
use std::io::BufRead;
use io::BufReader;
use fs::File;

fn parse_full_grid(file_path: &str) -> io::Result<Vec<Vec<u8>>> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let grid = reader
        .lines()
        .map(|line| line.map(|s| s.into_bytes()))
        .collect::<Result<Vec<Vec<u8>>, _>>()?;

    Ok(grid)
}

fn parse_hash_grid(file_path: &str) -> io::Result<Vec<Vec<usize>>> {
    let contents = fs::read_to_string(file_path)?;

    let grid: Vec<Vec<usize>> = contents
        .lines()
        .map(|line| {
            line.char_indices()
                .filter_map(|(col, ch)| if ch == '#' { Some(col) } else { None })
                .collect()
        })
        .collect();

    Ok(grid)
}

fn main() {
    let hash_grid = parse_hash_grid("./input_day_3.txt").unwrap();
    let full_grid = parse_full_grid("./input_day_3.txt").unwrap();
    let mut square_count : u32 = 0;

    for (row_index, row) in hash_grid.iter().enumerate() {
        for (left_side_index, left_side_value) in row.iter().enumerate() {
            if left_side_index + 1 <= row.len() {
                for right_side_index in left_side_index+1..row.len() {
                    let right_side_value = row[right_side_index];
                    let square_size = right_side_value - left_side_value;

                    if square_size + row_index < full_grid.len()
                        && full_grid[square_size + row_index][*left_side_value as usize] == b'#'
                        && full_grid[square_size + row_index][right_side_value] == b'#'
                    {
                        square_count += 1;
                    }
                }
            }
        }
    }
    println!("{}",square_count);
}
