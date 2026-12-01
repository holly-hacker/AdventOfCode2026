use std::collections::HashMap;

use crate::{utils, SolutionGold, SolutionSilver};

pub struct Day;

impl SolutionSilver<usize> for Day {
    const DAY: u32 = 1;
    const INPUT_SAMPLE: &'static str = include_str!("input_sample.txt");
    const INPUT_REAL: &'static str = include_str!("input_real.txt");

    fn calculate_silver(input: &str) -> usize {
        let mut hashmap = HashMap::new();
        input
            .trim_end_matches('\n')
            .split('\n')
            .map(utils::fast_parse_int)
            .for_each(|num| {
                hashmap.entry(num).and_modify(|e| *e += 1).or_insert(1);
            });

        let [a, b, c] = hashmap.into_iter().fold([(0, 0); 3], |mut acc, (k, v)| {
            if v > acc[0].1 {
                acc[2] = acc[1];
                acc[1] = acc[0];
                acc[0] = (k, v);
            } else if v > acc[1].1 {
                acc[2] = acc[1];
                acc[1] = (k, v);
            } else if v > acc[2].1 {
                acc[2] = (k, v);
            }

            acc
        });

        a.0 * b.0 * c.0
    }
}

impl SolutionGold<usize, usize> for Day {
    fn calculate_gold(input: &str) -> usize {
        let mut hashmap = HashMap::new();
        input
            .trim_end_matches('\n')
            .split('\n')
            .map(utils::fast_parse_int)
            .for_each(|num| {
                hashmap.entry(num).and_modify(|e| *e += 1).or_insert(1);
            });

        let [a, b, c] = hashmap
            .into_iter()
            .fold([(0, usize::MAX); 3], |mut acc, (k, v)| {
                if v < acc[0].1 {
                    acc[2] = acc[1];
                    acc[1] = acc[0];
                    acc[0] = (k, v);
                } else if v < acc[1].1 {
                    acc[2] = acc[1];
                    acc[1] = (k, v);
                } else if v < acc[2].1 {
                    acc[2] = (k, v);
                }

                acc
            });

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
