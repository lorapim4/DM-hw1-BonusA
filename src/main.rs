mod evaluator;
mod identity;
mod parser;
mod sets;

use std::collections::HashMap;
use std::io::{self, Write};
use std::time::{Duration, Instant};

use crate::evaluator::evaluate;
use crate::parser::parse_expression;
use crate::sets::Set;

const SEPARATOR: &str = "\x1b[3mZZZZZZZZZZZZZZZZZZZZZZZZZZZ\x1b[0m";
const BENCHMARK_TIME_LIMIT: Duration = Duration::from_secs(240);

fn main() {
    loop {
        println!();
        println!("{}", SEPARATOR);
        println!("         SET ENGINE");
        println!("{}", SEPARATOR);
        println!("1. Check set identity");
        println!("2. Evaluate set expression");
        println!("3. Set operations");
        println!("4. Compare identity algorithms");
        println!("5. Benchmark algorithms");
        println!("0. Exit");
        println!("{}", SEPARATOR);

        let choice = read_input("Choose option: ");

        match choice.as_str() {
            "1" => check_identity_menu(),
            "2" => evaluate_expression_menu(),
            "3" => set_operations_menu(),
            "4" => compare_algorithms_menu(),
            "5" => benchmark_algorithms_menu(),
            "0" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option"),
        }
    }
}

fn check_identity_menu() {
    let left = read_input("Enter left expression: ");
    let right = read_input("Enter right expression: ");
    let universe_size = read_universe_size();

    match identity::check_identity(&left, &right, universe_size) {
        Ok(result) => {
            if result.is_identity {
                println!();
                println!("The identity is TRUE.");
                println!("Checked assignments: {}", result.checked_assignments);
            } else {
                println!();
                println!("The identity is FALSE.");
                println!("Counterexample:");

                if let Some(sets) = result.counterexample {
                    print_sets(&sets);
                }
            }
        }
        Err(error) => {
            println!("Error: {}", error);
        }
    }
}

fn compare_algorithms_menu() {
    let left = read_input("Enter left expression: ");
    let right = read_input("Enter right expression: ");
    let universe_size = read_universe_size();

    println!();
    println!("Running brute-force algorithm...");

    let start = Instant::now();
    let brute_result = identity::check_identity_brute_force(&left, &right, universe_size);
    let brute_time = start.elapsed();

    println!("Running optimized algorithm...");

    let start = Instant::now();
    let optimized_result = identity::check_identity(&left, &right, universe_size);
    let optimized_time = start.elapsed();

    match (brute_result, optimized_result) {
        (Ok(brute), Ok(optimized)) => {
            println!();
            println!("{}", SEPARATOR);
            println!("BRUTE-FORCE ALGORITHM");
            println!("{}", SEPARATOR);
            println!("Identity: {}", brute.is_identity);
            println!("Checked assignments: {}", brute.checked_assignments);
            println!("Time: {:?}", brute_time);

            println!();
            println!("{}", SEPARATOR);
            println!("OPTIMIZED ALGORITHM");
            println!("{}", SEPARATOR);
            println!("Identity: {}", optimized.is_identity);
            println!("Checked assignments: {}", optimized.checked_assignments);
            println!("Time: {:?}", optimized_time);

            println!();
            println!("{}", SEPARATOR);
            println!("COMPARISON");
            println!("{}", SEPARATOR);

            if brute.is_identity != optimized.is_identity {
                println!("ERROR: algorithms returned different results.");
            } else {
                println!("Both algorithms returned the same result.");

                if optimized_time.as_nanos() > 0 {
                    let speedup = brute_time.as_secs_f64() / optimized_time.as_secs_f64();

                    println!("Time speedup: {:.2}x", speedup);
                } else {
                    println!("Time speedup: too small to measure.");
                }
            }

            println!(
                "Assignment reduction: {} times",
                brute.checked_assignments / optimized.checked_assignments.max(1)
            );
        }
        (Err(error), _) => {
            println!("Brute-force error: {}", error);
        }
        (_, Err(error)) => {
            println!("Optimized algorithm error: {}", error);
        }
    }
}

fn benchmark_algorithms_menu() {
    let left = "A | B | C | D";
    let right = "D | C | B | A";

    println!();
    println!("BENCHMARK");
    println!("Variables: 4");
    println!("Left expression: {}", left);
    println!("Right expression: {}", right);
    println!("Brute-force time limit: {:?}", BENCHMARK_TIME_LIMIT);
    println!();

    println!(
        "{:<8} {:<18} {:<18} {:<16} {:<16}",
        "n", "Brute assignments", "Optimized", "Brute time", "Optimized time"
    );

    println!("{}", SEPARATOR);

    for universe_size in 1..=8 {
        let total_bits = 4 * universe_size;
        let theoretical_assignments = 1u128 << total_bits;

        let brute_start = Instant::now();

        let brute_result = identity::check_identity_brute_force_limited(
            left,
            right,
            universe_size,
            BENCHMARK_TIME_LIMIT,
        );

        let brute_time = brute_start.elapsed();

        let optimized_start = Instant::now();

        let optimized_result = identity::check_identity(left, right, universe_size);

        let optimized_time = optimized_start.elapsed();

        let brute_text = match brute_result {
            Ok(Some(result)) => {
                format!("{}", result.checked_assignments)
            }
            Ok(None) => {
                format!("> {}", theoretical_assignments.min(usize::MAX as u128))
            }
            Err(error) => {
                println!("Brute-force error for n = {}: {}", universe_size, error);
                continue;
            }
        };

        let optimized_text = match optimized_result {
            Ok(result) => format!("{}", result.checked_assignments),
            Err(error) => {
                println!("Optimized algorithm error: {}", error);
                continue;
            }
        };

        let brute_time_text = format!("{:?}", brute_time);
        let optimized_time_text = format!("{:?}", optimized_time);

        println!(
            "{:<8} {:<18} {:<18} {:<16} {:<16}",
            universe_size, brute_text, optimized_text, brute_time_text, optimized_time_text
        );
    }

    println!();
    println!("Theoretical number of brute-force assignments:");

    for universe_size in 1..=8 {
        let assignments = 1u128 << (4 * universe_size);

        println!("n = {}: {} assignments", universe_size, assignments);
    }

    println!();
    println!("The optimized algorithm checks at most 16 assignments.");
    println!("A '>' sign means that the brute-force run was interrupted.");
}

fn evaluate_expression_menu() {
    let universe_size = read_universe_size();
    let count = read_number("Enter number of sets: ");

    let mut variables = HashMap::new();

    for _ in 0..count {
        let name = read_input("Enter set name: ");
        let elements = read_elements(universe_size);
        let set = Set::from_indices(universe_size, &elements);

        variables.insert(name, set);
    }

    let expression = read_input("Enter expression: ");

    match parse_expression(&expression) {
        Ok(parsed) => match evaluate(&parsed, &variables, universe_size) {
            Ok(result) => {
                println!();
                println!("Result: {:?}", result.elements());
                println!("Cardinality: {}", result.cardinality());
            }
            Err(error) => {
                println!("Error: {}", error);
            }
        },
        Err(error) => {
            println!("Error: {}", error);
        }
    }
}

fn set_operations_menu() {
    let universe_size = read_universe_size();

    println!("Enter elements of set A:");
    let first_elements = read_elements(universe_size);

    println!("Enter elements of set B:");
    let second_elements = read_elements(universe_size);

    let first = Set::from_indices(universe_size, &first_elements);
    let second = Set::from_indices(universe_size, &second_elements);

    println!();
    println!("A = {:?}", first.elements());
    println!("B = {:?}", second.elements());

    println!("A union B = {:?}", first.union(&second).elements());
    println!(
        "A intersection B = {:?}",
        first.intersection(&second).elements()
    );
    println!(
        "A difference B = {:?}",
        first.difference(&second).elements()
    );
    println!(
        "A symmetric difference B = {:?}",
        first.symmetric_difference(&second).elements()
    );
    println!("Complement of A = {:?}", first.complement().elements());

    println!("A is subset of B: {}", first.is_subset(&second));
    println!("B is subset of A: {}", second.is_subset(&first));

    println!("Cardinality of A: {}", first.cardinality());
    println!("Cardinality of B: {}", second.cardinality());

    if first.cardinality() > 20 {
        println!("Power set of A is too large to display.");
    } else {
        match first.power_set() {
            Some(power_set) => {
                println!("Power set of A:");

                for subset in power_set {
                    println!("{:?}", subset.elements());
                }
            }
            None => {
                println!("Power set of A is too large to calculate.");
            }
        }
    }
}

fn print_sets(sets: &HashMap<String, Set>) {
    let mut variables: Vec<_> = sets.iter().collect();
    variables.sort_by_key(|(name, _)| *name);

    for (name, set) in variables {
        println!("{} = {:?}", name, set.elements());
    }
}

fn read_elements(universe_size: usize) -> Vec<usize> {
    loop {
        let input = read_input("Enter elements separated by spaces: ");

        let mut elements = Vec::new();
        let mut valid = true;

        for value in input.split_whitespace() {
            match value.parse::<usize>() {
                Ok(element) if element < universe_size => {
                    elements.push(element);
                }
                _ => {
                    valid = false;
                    break;
                }
            }
        }

        if valid {
            elements.sort();
            elements.dedup();
            return elements;
        }

        println!(
            "Invalid elements. Enter numbers from 0 to {}.",
            universe_size.saturating_sub(1)
        );
    }
}

fn read_universe_size() -> usize {
    read_number("Enter universe size: ")
}

fn read_number(message: &str) -> usize {
    loop {
        let input = read_input(message);

        match input.parse::<usize>() {
            Ok(number) => return number,
            Err(_) => println!("Enter a valid non-negative integer."),
        }
    }
}

fn read_input(message: &str) -> String {
    loop {
        print!("{}", message);
        io::stdout().flush().unwrap();

        let mut input = String::new();

        io::stdin().read_line(&mut input).unwrap();

        let input = input.trim().to_string();

        if !input.is_empty() {
            return input;
        }

        println!("Input cannot be empty.");
    }
}
