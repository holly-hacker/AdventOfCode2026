use crate::{utils, SolutionGold, SolutionSilver};

pub struct Day;

impl SolutionSilver<usize> for Day {
    const DAY: u32 = 1;
    const INPUT_SAMPLE: &'static str = include_str!("input_sample.txt");
    const INPUT_REAL: &'static str = include_str!("input_real.txt");

    fn calculate_silver(input: &str) -> usize {
        // direct-address table is a lot faster than hashmap for this few keys
        let mut map = [0u32; 1000];
        input
            .trim_end_matches('\n')
            .split('\n')
            .map(utils::fast_parse_int)
            .for_each(|num| map[num] += 1);

        let [a, b, c] = map
            .into_iter()
            .enumerate()
            .fold([(0, 0); 3], |acc, (k, v)| {
                // most common case is no change, so optimize for that by checking lowest number first
                if v > acc[2].1 {
                    if v > acc[1].1 {
                        if v > acc[0].1 {
                            [(k, v), acc[0], acc[1]]
                        } else {
                            [acc[0], (k, v), acc[1]]
                        }
                    } else {
                        [acc[0], acc[1], (k, v)]
                    }
                } else {
                    acc
                }
            });

        a.0 * b.0 * c.0
    }
}

impl SolutionGold<usize, usize> for Day {
    fn calculate_gold(input: &str) -> usize {
        // direct-address table is a lot faster than hashmap for this few keys
        let mut map = [0u32; 1000];
        input
            .trim_end_matches('\n')
            .split('\n')
            .map(utils::fast_parse_int)
            .for_each(|num| map[num] += 1);

        let [a, b, c] = map.into_iter().enumerate().filter(|&(_, x)| x != 0).fold(
            [(0, u32::MAX); 3],
            |acc, (k, v)| {
                if v < acc[2].1 {
                    if v < acc[1].1 {
                        if v < acc[0].1 {
                            [(k, v), acc[0], acc[1]]
                        } else {
                            [acc[0], (k, v), acc[1]]
                        }
                    } else {
                        [acc[0], acc[1], (k, v)]
                    }
                } else {
                    acc
                }
            },
        );

        a.0 * b.0 * c.0
    }
}

#[test]
fn test_silver_sample() {
    let output = Day::calculate_silver(Day::INPUT_SAMPLE);
    assert_eq!(186276, output);
}

#[test]
fn test_silver_real() {
    let output = Day::calculate_silver(Day::INPUT_REAL);
    assert_eq!(138371296, output);
}

#[test]
fn test_gold_sample() {
    let output = Day::calculate_gold(Day::INPUT_SAMPLE_GOLD);
    assert_eq!(193050, output);
}

#[test]
fn test_gold_real() {
    let output = Day::calculate_gold(Day::INPUT_REAL);
    assert_eq!(445611491, output);
}
