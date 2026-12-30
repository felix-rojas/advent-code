use std::collections::HashSet;
use std::fs;
use std::io;

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Point {
    row_index: isize,
    col_index: isize,
}

impl Point {
    fn rotates_90_cw_around(self, pivot: Self) -> Self {
        let dr = self.row_index - pivot.row_index;
        let dc = self.col_index - pivot.col_index;

        Self {
            row_index: pivot.row_index + dc,
            col_index: pivot.col_index - dr,
        }
    }

    fn rotates_90_ccw_around(self, pivot: Self) -> Self {
        let dr = self.row_index - pivot.row_index;
        let dc = self.col_index - pivot.col_index;

        Self {
            row_index: pivot.row_index - dc,
            col_index: pivot.col_index + dr,
        }
    }
}

// Saves the coordinates and establishes the leftmost bound and rightmost bound
// Crop anything outside these borders
fn parse_points(file_path: &str) -> io::Result<(Vec<Point>, HashSet<Point>, isize, isize)> {
    let contents = fs::read_to_string(file_path)?;
    let mut points = Vec::new();

    let mut leftmost_bound = isize::MAX;
    let mut rightmost_bound = isize::MIN;

    for (row, line) in contents.lines().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == '#' {
                leftmost_bound = leftmost_bound.min(col as isize);
                rightmost_bound = rightmost_bound.max(col as isize);
                points.push(Point {
                    row_index: row as isize,
                    col_index: col as isize,
                });
            }
        }
    }

    // Save into hashset for constant lookup of the coordinates
    let coordinate_lookup: HashSet<Point> = points.iter().copied().collect();
    Ok((points, coordinate_lookup, leftmost_bound, rightmost_bound))
}

fn count_squares(points: &Vec<Point>, lookup: &HashSet<Point>,
                 leftmost_bound:isize, rightmost_bound:isize) -> (isize, isize) {
    // Because points are sorted by row_index,
    // the last element holds the global max_row_size.
    let max_row_size = points[points.len() - 1].row_index;

    let mut axis_aligned_count: isize = 0;
    let mut tilted_count: isize = 0;

    for (row_index_of_points_vector, &top_left_corner) in points.iter().enumerate() {
        // Once top_left_corner reaches max_row_size, no valid bot_right_corner can exist
        if top_left_corner.row_index >= max_row_size {
            break;
        }

        // A point on the rightmost_bound has no point to its right LOL
        if top_left_corner.col_index >= rightmost_bound {
            continue;
        }

        // The max row distance is the smallest of the distance between the
        let max_row_distance = (top_left_corner.col_index - leftmost_bound)
                           .min(max_row_size - 1 - top_left_corner.row_index);

        for &top_right_corner in &points[(row_index_of_points_vector + 1)..] {
            let row_distance = top_right_corner.row_index - top_left_corner.row_index;

            // Should the row_distance exceed the maximum distance
            // then there is nothing to check anymore
            if row_distance > max_row_distance {
                break;
            }

            let col_distance = top_right_corner.col_index - top_left_corner.col_index;

            // Pruning
            // Column distance > 0
            // OR bot_right_corner fits within max_row_size
            // before looking
            if col_distance <= 0 || top_right_corner.row_index + col_distance > max_row_size {
                continue;
            }

            let bot_left_corner  = top_right_corner.rotates_90_cw_around(top_left_corner);
            let bot_right_corner = top_left_corner.rotates_90_ccw_around(top_right_corner);

            if lookup.contains(&bot_left_corner) && lookup.contains(&bot_right_corner) {
                if row_distance == 0 {
                    axis_aligned_count += 1;
                } else {
                    tilted_count += 1;
                }
            }
        }
    }
    (axis_aligned_count, tilted_count)
}

fn main() -> io::Result<()> {
    let (points, lookup, leftmost_bound, rightmost_bound) =
        parse_points("./input_day_3.txt")?;

    let (axis_aligned, tilted) =
        count_squares(&points, &lookup, leftmost_bound, rightmost_bound);

    println!("Axis-aligned squares: {}", axis_aligned);
    println!("Diagonal squares: {}", tilted);
    println!("Total: {}", axis_aligned + tilted);
    Ok(())
}