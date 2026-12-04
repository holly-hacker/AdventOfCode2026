use bstr::ByteSlice;

use crate::{SolutionGold, SolutionSilver};

pub struct Day;

impl SolutionSilver<usize> for Day {
    const DAY: u32 = 2;
    const INPUT_SAMPLE: &'static str = include_str!("input_sample.txt");
    const INPUT_REAL: &'static str = include_str!("input_real.txt");

    fn calculate_silver(input: &str) -> usize {
        input
            .as_bytes()
            .trim_suffix(b"\n")
            .split(|&x| x == b'\n')
            .map(|input_line| {
                // leading and trailing wildcards don't affect count
                let line = input_line.trim_with(|c| c == '?');

                // only wildcards or only 1 color means 1 instruction
                if line.is_empty() || line.len() == 1 {
                    return 1;
                }

                // trivial solution, can't have interior wildcards
                if line.len() == 2 {
                    return if line[0] == line[1] { 1 } else { 2 };
                }

                // for now, assume a solution is always possible, so don't calculate len upper bound
                // for simplicity, don't calculate len lower bound
                for pattern_len in 1..=line.len() {
                    let mut pattern = vec![0u8; pattern_len];
                    pattern.copy_from_slice(&line[..pattern_len]);

                    // TODO: could start at 1 actually
                    debug_assert_eq!(pattern[0], line[0]);

                    let mut valid = true;
                    for i in 0..line.len() {
                        if line[i] != b'?' && pattern[i % pattern_len] != line[i] {
                            if pattern[i % pattern_len] == b'?' {
                                pattern[i % pattern_len] = line[i];
                            } else {
                                valid = false;
                                break;
                            }
                        }
                    }

                    if valid {
                        return pattern_len;
                    }
                }

                unreachable!("unmatched")
            })
            .inspect(|x| {
                debug_assert!(*x > 0);
            })
            .sum()
    }
}

impl SolutionGold<usize, usize> for Day {
    const INPUT_SAMPLE_GOLD: &'static str = include_str!("input_sample_gold.txt");

    fn calculate_gold(input: &str) -> usize {
        let mut input = input.as_bytes().to_vec();
        input.retain(|&x| x != b'\n');

        // leading and trailing wildcards don't affect count
        let line = input.trim_prefix(b"?").trim_suffix(b"?");

        // only wildcards or only 1 color means 1 instruction
        if line.is_empty() || line.len() == 1 {
            return 1;
        }

        // trivial solution, can't have interior wildcards
        if line.len() == 2 {
            return if line[0] == line[1] { 1 } else { 2 };
        }

        // for now, assume a solution is always possible, so don't calculate len upper bound
        // for simplicity, don't calculate len lower bound
        for pattern_len in 1..=line.len() {
            let mut pattern = vec![0u8; pattern_len];
            pattern.copy_from_slice(&line[..pattern_len]);

            // TODO: could start at 1 actually
            debug_assert_eq!(pattern[0], line[0]);

            let mut valid = true;
            for i in 0..line.len() {
                if line[i] != b'?' && pattern[i % pattern_len] != line[i] {
                    if pattern[i % pattern_len] == b'?' {
                        pattern[i % pattern_len] = line[i];
                    } else {
                        valid = false;
                        break;
                    }
                }
            }

            if valid {
                return pattern_len;
            }
        }

        unreachable!("unmatched")
    }
}

#[test]
fn test_silver_sample() {
    let output = Day::calculate_silver(Day::INPUT_SAMPLE);
    assert_eq!(16, output);
}

#[test]
fn test_silver_extra() {
    // provided inputs
    assert_eq!(3, Day::calculate_silver("rgbrgbrgbr"));
    assert_eq!(2, Day::calculate_silver("?rv"));
    assert_eq!(5, Day::calculate_silver("o??v???y"));
    assert_eq!(4, Day::calculate_silver("??bg?v??"));
    assert_eq!(1, Day::calculate_silver("??b?????"));
    assert_eq!(1, Day::calculate_silver("???"));

    // specific failure cases
    assert_eq!(1, Day::calculate_silver("??r"));
}

#[test]
fn test_silver_real() {
    let output = Day::calculate_silver(Day::INPUT_REAL);
    assert_eq!(7934, output);
}

#[test]
fn test_gold_sample() {
    let output = Day::calculate_gold(Day::INPUT_SAMPLE_GOLD);
    assert_eq!(16, output);
}

#[test]
fn test_gold_real() {
    let output = Day::calculate_gold(Day::INPUT_REAL);
    assert_eq!(1684, output);
}
