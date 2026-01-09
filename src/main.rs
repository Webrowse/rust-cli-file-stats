use std::env;
use std::fs;
use std::process;

fn main() {
    let mut args = env::args().skip(1);

    let path = match args.next() {
        Some(p) => p,
        None => {
            eprintln!("usage: num_stats <file>");
            process::exit(1);
        }
    };

    let contents = match fs::read_to_string(&path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error reading file: {}", e);
            process::exit(1);
        }
    };

    let numbers = match parse_numbers(&contents) {
        Ok(nums) => nums,
        Err(e) => {
            eprintln!("error: {}", e);
            process::exit(1);
        }
    };

    if numbers.is_empty() {
        eprintln!("error: no valid numbers found in file");
        process::exit(1);
    }

    let stats = compute_stats(&numbers);
    print_stats(stats);
}

fn parse_numbers(input: &str) -> Result<Vec<i64>, String> {
    let mut nums = Vec::new();

    for (idx, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let n: i64 = line
            .parse()
            .map_err(|_| format!("invalid number on line {}", idx + 1))?;

        nums.push(n);
    }

    Ok(nums)
}

fn compute_stats(nums: &[i64]) -> (i64, i64, f64) {
    let mut min = nums[0];
    let mut max = nums[0];
    let mut sum: i64 = 0;

    for &n in nums {
        if n < min {
            min = n;
        }
        if n > max {
            max = n;
        }
        sum += n;
    }

    let avg = sum as f64 / nums.len() as f64;
    (min, max, avg)
}

fn print_stats(stats: (i64, i64, f64)) {
    println!("min: {}", stats.0);
    println!("max: {}", stats.1);
    println!("avg: {:.2}", stats.2);
}
