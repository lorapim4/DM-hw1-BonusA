use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::evaluator::evaluate;
use crate::parser::{collect_variables, parse_expression};
use crate::sets::Set;

const MAX_VARIABLES: usize = 20;
const TIME_CHECK_INTERVAL: usize = 1024;

pub struct IdentityResult {
    pub is_identity: bool,
    pub counterexample: Option<HashMap<String, Set>>,
    pub checked_assignments: usize,
}

fn prepare_expressions(
    left: &str,
    right: &str,
) -> Result<(crate::parser::Expr, crate::parser::Expr, Vec<String>), String> {
    let left_expression = parse_expression(left)?;
    let right_expression = parse_expression(right)?;

    let mut variables = collect_variables(&left_expression);
    variables.extend(collect_variables(&right_expression));
    variables.sort();
    variables.dedup();

    if variables.len() > MAX_VARIABLES {
        return Err("Too many variables to check".to_string());
    }

    Ok((left_expression, right_expression, variables))
}

pub fn check_identity(
    left: &str,
    right: &str,
    universe_size: usize,
) -> Result<IdentityResult, String> {
    let (left_expression, right_expression, variables) = prepare_expressions(left, right)?;

    if universe_size == 0 {
        return Ok(IdentityResult {
            is_identity: true,
            counterexample: None,
            checked_assignments: 1,
        });
    }

    let combinations = 1usize << variables.len();

    for mask in 0..combinations {
        let mut sets = HashMap::new();

        for (i, name) in variables.iter().enumerate() {
            let mut set = Set::new(universe_size);

            if mask & (1usize << i) != 0 {
                set.insert(0);
            }

            sets.insert(name.clone(), set);
        }

        let left_result = evaluate(&left_expression, &sets, universe_size)?;
        let right_result = evaluate(&right_expression, &sets, universe_size)?;

        if left_result != right_result {
            return Ok(IdentityResult {
                is_identity: false,
                counterexample: Some(sets),
                checked_assignments: mask + 1,
            });
        }
    }

    Ok(IdentityResult {
        is_identity: true,
        counterexample: None,
        checked_assignments: combinations,
    })
}

pub fn check_identity_brute_force(
    left: &str,
    right: &str,
    universe_size: usize,
) -> Result<IdentityResult, String> {
    check_identity_brute_force_internal(left, right, universe_size, None)?
        .ok_or("Brute-force check was interrupted".to_string())
}

pub fn check_identity_brute_force_limited(
    left: &str,
    right: &str,
    universe_size: usize,
    time_limit: Duration,
) -> Result<Option<IdentityResult>, String> {
    check_identity_brute_force_internal(left, right, universe_size, Some(time_limit))
}

fn check_identity_brute_force_internal(
    left: &str,
    right: &str,
    universe_size: usize,
    time_limit: Option<Duration>,
) -> Result<Option<IdentityResult>, String> {
    let (left_expression, right_expression, variables) = prepare_expressions(left, right)?;

    let total_bits = variables
        .len()
        .checked_mul(universe_size)
        .ok_or("Too many assignments to check".to_string())?;

    if total_bits >= usize::BITS as usize {
        return Err("Too many assignments to check".to_string());
    }

    let combinations = 1usize << total_bits;
    let start = Instant::now();

    for mask in 0..combinations {
        if mask % TIME_CHECK_INTERVAL == 0 {
            if let Some(limit) = time_limit {
                if start.elapsed() >= limit {
                    return Ok(None);
                }
            }
        }

        let mut sets = HashMap::new();

        for (i, name) in variables.iter().enumerate() {
            let mut set = Set::new(universe_size);

            for element in 0..universe_size {
                let bit = i * universe_size + element;

                if mask & (1usize << bit) != 0 {
                    set.insert(element);
                }
            }

            sets.insert(name.clone(), set);
        }

        let left_result = evaluate(&left_expression, &sets, universe_size)?;
        let right_result = evaluate(&right_expression, &sets, universe_size)?;

        if left_result != right_result {
            return Ok(Some(IdentityResult {
                is_identity: false,
                counterexample: Some(sets),
                checked_assignments: mask + 1,
            }));
        }
    }

    Ok(Some(IdentityResult {
        is_identity: true,
        counterexample: None,
        checked_assignments: combinations,
    }))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::{check_identity, check_identity_brute_force, check_identity_brute_force_limited};

    #[test]
    fn checks_commutativity_of_union() {
        let result = check_identity("A | B", "B | A", 5).unwrap();

        assert!(result.is_identity);
        assert!(result.counterexample.is_none());
    }

    #[test]
    fn finds_counterexample() {
        let result = check_identity("A & B", "A | B", 5).unwrap();

        assert!(!result.is_identity);
        assert!(result.counterexample.is_some());
    }

    #[test]
    fn checks_de_morgan_law() {
        let result = check_identity("!(A | B)", "!A & !B", 5).unwrap();

        assert!(result.is_identity);
    }

    #[test]
    fn checks_double_complement() {
        let result = check_identity("!!A", "A", 5).unwrap();

        assert!(result.is_identity);
    }

    #[test]
    fn finds_counterexample_for_different_variables() {
        let result = check_identity("A", "B", 5).unwrap();

        assert!(!result.is_identity);

        let counterexample = result.counterexample.unwrap();

        assert_ne!(
            counterexample.get("A").unwrap(),
            counterexample.get("B").unwrap()
        );
    }

    #[test]
    fn finds_counterexample_for_difference() {
        let result = check_identity("A - B", "A", 5).unwrap();

        assert!(!result.is_identity);
        assert!(result.counterexample.is_some());
    }

    #[test]
    fn checks_identity_with_empty_universe() {
        let result = check_identity("A", "B", 0).unwrap();

        assert!(result.is_identity);
        assert_eq!(result.checked_assignments, 1);
    }

    #[test]
    fn rejects_too_many_variables() {
        let variables: Vec<String> = (0..21).map(|i| format!("A{}", i)).collect();

        let expression = variables.join(" | ");
        let result = check_identity(&expression, "A0", 5);

        assert!(result.is_err());
    }

    #[test]
    fn brute_force_checks_all_assignments() {
        let result = check_identity_brute_force("A | B", "B | A", 3).unwrap();

        assert!(result.is_identity);
        assert_eq!(result.checked_assignments, 64);
    }

    #[test]
    fn optimized_checks_fewer_assignments() {
        let result = check_identity("A | B", "B | A", 3).unwrap();

        assert!(result.is_identity);
        assert_eq!(result.checked_assignments, 4);
    }

    #[test]
    fn brute_force_finds_counterexample() {
        let result = check_identity_brute_force("A", "B", 2).unwrap();

        assert!(!result.is_identity);
        assert!(result.counterexample.is_some());
    }

    #[test]
    fn limited_brute_force_stops_after_time_limit() {
        let result =
            check_identity_brute_force_limited("A | B", "B | A", 3, Duration::ZERO).unwrap();

        assert!(result.is_none());
    }

    #[test]
    fn limited_brute_force_can_finish() {
        let result =
            check_identity_brute_force_limited("A | B", "B | A", 3, Duration::from_secs(5))
                .unwrap()
                .unwrap();

        assert!(result.is_identity);
        assert_eq!(result.checked_assignments, 64);
    }
}
