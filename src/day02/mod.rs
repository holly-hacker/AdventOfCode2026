use crate::{SolutionGold, SolutionSilver};

pub struct Day;

impl SolutionSilver<usize> for Day {
    const DAY: u32 = 2;
    const INPUT_SAMPLE: &'static str = include_str!("input_sample.txt");
    const INPUT_REAL: &'static str = include_str!("input_real.txt");

    fn calculate_silver(input: &str) -> usize {
        let input = input.trim_ascii_end().as_bytes();

        let mut total_index = 0;
        let mut prev_index = 0;
        for &b in input {
            let index = match b {
                b'r' => 0,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                _ => unreachable!(),
            };
            let mut diff = index - prev_index;
            if diff <= 0 {
                diff += 6;
            }

            total_index += diff;
            prev_index = total_index % 6;
        }

        total_index as usize
    }
}

impl SolutionGold<usize, usize> for Day {
    const INPUT_SAMPLE_GOLD: &'static str = include_str!("input_sample_gold.txt");
    fn calculate_gold(input: &str) -> usize {
        let mut counts = [0usize; 6];

        for &b in input.trim_ascii_end().as_bytes() {
            let index = match b {
                b'r' => 0,
                b'v' => 1,
                b'b' => 2,
                b'g' => 3,
                b'y' => 4,
                b'o' => 5,
                _ => unreachable!(),
            };
            counts[index] += 1;
        }

        // score for each time you skip to the same color
        let repeat_score = counts
            .iter()
            .map(|num| num.saturating_sub(1))
            .sum::<usize>()
            * 6;

        // score for the first red, if any
        let red_score = if counts[0] > 0 { 6 } else { 0 };

        // score for jumping to the next color, assuming each color exists
        let color_change_score = 5 * 5;

        // if a non-red color does not exist, you lose out on jumping to it
        let sub_num: usize = counts
            .iter()
            .skip(1)
            .map(|num| if *num > 0 { 0 } else { 5 })
            .sum();

        // if a color does not exist, lose 1 score due to a shorter jump, but only if not the last
        // color
        let mut skip_miss_score = 0;
        let mut zero_count = 0;
        for i in 0..6 {
            if counts[i] == 0 {
                zero_count += 1;
            } else {
                skip_miss_score += zero_count;
                zero_count = 0;
            }
        }
        // NOTE: zero_count may be non-zero, which is normal

        repeat_score + red_score + color_change_score - sub_num - skip_miss_score
    }
}

#[test]
fn test_silver_sample() {
    let output = Day::calculate_silver(Day::INPUT_SAMPLE);
    assert_eq!(16, output);
}

#[test]
fn test_silver_real() {
    let output = Day::calculate_silver(Day::INPUT_REAL);
    assert_eq!(3692, output);
}

#[test]
fn test_gold_sample() {
    let output = Day::calculate_gold(Day::INPUT_SAMPLE_GOLD);
    assert_eq!(32, output);
}

#[test]
fn test_gold_sample_2() {
    let output = Day::calculate_gold("vrvbvg");
    assert_eq!(33, output);
}

#[test]
fn test_gold_sample_3() {
    let output = Day::calculate_gold("groovyyoyo");
    assert_eq!(55, output);
}

#[test]
fn test_gold_sample_4() {
    let output = Day::calculate_gold("roygbvroygbvroygbv");
    assert_eq!(103, output);
}

#[test]
fn test_gold_real() {
    let output = Day::calculate_gold(Day::INPUT_REAL);
    assert_eq!(6079, output);
}
