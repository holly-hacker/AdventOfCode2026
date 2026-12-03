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
        for top_left in input
            .iter()
            .enumerate()
            .filter_map(|(i, &x)| (x == b'#').then_some(i))
        {
            let x = top_left % stride;
            let y = top_left / stride;

            let x_range = 1..(width - x); // same x means we selected the wrong corner
            let y_range = 0..(height - y);

            // loop over possible positions for next corner
            for offs_y in y_range {
                for offs_x in x_range.clone() {
                    let corner_2_x = x + offs_x;
                    let corner_2_y = y + offs_y;

                    if input[corner_2_x + corner_2_y * stride] != b'#' {
                        continue;
                    }

                    // check the third/bottom corner
                    let corner_3_y = corner_2_y + offs_x;
                    if corner_3_y >= height {
                        continue; // oob
                    }

                    let Some(corner_3_x) = corner_2_x.checked_sub(offs_y) else {
                        continue; // oob
                    };

                    if input[corner_3_x + corner_3_y * stride] != b'#' {
                        continue; // not a #
                    }

                    // check the fourth/left corner
                    let Some(corner_4_x) = corner_3_x.checked_sub(offs_x) else {
                        continue;
                    };

                    let corner_4_y = y + offs_x;

                    if input[corner_4_x + corner_4_y * stride] != b'#' {
                        continue; // not a #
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
