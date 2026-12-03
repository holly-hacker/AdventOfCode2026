use crate::{SolutionGold, SolutionSilver};

pub struct Day;

impl SolutionSilver<usize> for Day {
    const DAY: u32 = 2;
    const INPUT_SAMPLE: &'static str = include_str!("input_sample.txt");
    const INPUT_REAL: &'static str = include_str!("input_real.txt");

    fn calculate_silver(input: &str) -> usize {
        let input = input.as_bytes();
        let width = input.iter().position(|&x| x == b'\n').unwrap();
        let stride = width + 1;
        let height = input.len() / stride;

        // loop over inputs, assume top left corner, then check other 3 corners
        let mut count = 0;
        for top_left in input
            .iter()
            .enumerate()
            .filter_map(|(i, &x)| (x == b'#').then_some(i))
        {
            let x = top_left % stride;
            let y = top_left / stride;

            // max sizes to check
            let search_count = (width - x - 1).min(height - y - 1);

            let left = x;
            let top = y * stride;
            for size in 1..=search_count {
                debug_assert_eq!(input[top + left], b'#');

                let right = x + size;
                let bottom = (y + size) * stride;

                if input[top + right] == b'#'
                    && input[bottom + left] == b'#'
                    && input[bottom + right] == b'#'
                {
                    count += 1;
                }
            }
        }

        count
    }
}

impl SolutionGold<usize, usize> for Day {
    const INPUT_SAMPLE_GOLD: &'static str = include_str!("input_sample_gold.txt");

    fn calculate_gold(input: &str) -> usize {
        let input = input.as_bytes();
        let width = input.iter().position(|&x| x == b'\n').unwrap();
        let stride = width + 1;
        let height = input.len() / stride;

        // loop over inputs, assume top left corner, then check other 3 corners
        let mut count = 0;
        for corner_1_index in input
            .iter()
            .enumerate()
            .filter_map(|(i, &x)| (x == b'#').then_some(i))
        {
            let x = corner_1_index % stride;
            let y = corner_1_index / stride;

            // loop over possible positions for next corner
            let y_range_max = (height - y).min(x + 1);
            for offs_y in 0..y_range_max {
                debug_assert!(x >= offs_y); // enforced by `.min` on `y_range`

                let corner_2_y = y + offs_y;
                let corner_4_x = x - offs_y;

                let x_range_max = (width - x).min(height - y - offs_y);

                for offs_x in 1..x_range_max {
                    debug_assert!(y + offs_x + offs_y < height);

                    // for some reason, merging these checks makes the code slower?
                    let corner_2_x = x + offs_x;
                    if input[corner_2_x + corner_2_y * stride] != b'#' {
                        continue;
                    }

                    let corner_4_y = y + offs_x;
                    if input[corner_4_x + corner_4_y * stride] != b'#' {
                        continue;
                    }

                    let corner_3_x = corner_4_x + offs_x;
                    let corner_3_y = corner_2_y + offs_x;
                    if input[corner_3_x + corner_3_y * stride] != b'#' {
                        continue;
                    }

                    count += 1;
                }
            }
        }

        count
    }
}

#[test]
fn test_silver_sample() {
    let output = Day::calculate_silver(Day::INPUT_SAMPLE);
    assert_eq!(5, output);
}

#[test]
fn test_silver_samples_single_1() {
    assert_eq!(
        1,
        Day::calculate_silver("#...#\n.....\n.....\n.....\n#...#\n")
    );
}
#[test]
fn test_silver_samples_single_2() {
    assert_eq!(
        1,
        Day::calculate_silver(".#..#\n.....\n.....\n.#..#\n.....\n")
    );
}
#[test]
fn test_silver_samples_single_3() {
    assert_eq!(
        1,
        Day::calculate_silver(".....\n.....\n.##..\n.##..\n.....\n")
    );
}
#[test]
fn test_silver_samples_single_4() {
    assert_eq!(
        1,
        Day::calculate_silver("#.###\n.##.#\n##.##\n.#.#.\n.##.#\n")
    );
}

#[test]
fn test_silver_real() {
    let output = Day::calculate_silver(Day::INPUT_REAL);
    assert_eq!(387, output);
}

#[test]
fn test_gold_sample() {
    let output = Day::calculate_gold(Day::INPUT_SAMPLE_GOLD);
    assert_eq!(5, output);
}

#[test]
fn test_gold_real() {
    let output = Day::calculate_gold(Day::INPUT_REAL);
    assert_eq!(1916, output);
}
