use std::collections::HashMap;

use crate::parser::Expr;
use crate::sets::Set;

pub fn evaluate(
    expression: &Expr,
    variables: &HashMap<String, Set>,
    universe_size: usize,
) -> Result<Set, String> {
    match expression {
        Expr::Variable(name) => {
            let set = variables
                .get(name)
                .ok_or_else(|| format!("Unknown variable: {}", name))?;

            if set.size() != universe_size {
                return Err(format!("Invalid universe size for variable: {}", name));
            }

            Ok(set.clone())
        }

        Expr::Union(left, right) => {
            let a = evaluate(left, variables, universe_size)?;
            let b = evaluate(right, variables, universe_size)?;
            Ok(a.union(&b))
        }

        Expr::Intersection(left, right) => {
            let a = evaluate(left, variables, universe_size)?;
            let b = evaluate(right, variables, universe_size)?;
            Ok(a.intersection(&b))
        }

        Expr::Difference(left, right) => {
            let a = evaluate(left, variables, universe_size)?;
            let b = evaluate(right, variables, universe_size)?;
            Ok(a.difference(&b))
        }

        Expr::SymmetricDifference(left, right) => {
            let a = evaluate(left, variables, universe_size)?;
            let b = evaluate(right, variables, universe_size)?;
            Ok(a.symmetric_difference(&b))
        }

        Expr::Complement(expression) => {
            let set = evaluate(expression, variables, universe_size)?;
            Ok(set.complement())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::evaluate;
    use crate::parser::parse_expression;
    use crate::sets::Set;
    use std::collections::HashMap;

    fn create_variables() -> HashMap<String, Set> {
        let mut variables = HashMap::new();

        variables.insert("A".to_string(), Set::from_indices(5, &[0, 2, 4]));
        variables.insert("B".to_string(), Set::from_indices(5, &[1, 2, 3]));
        variables.insert("C".to_string(), Set::from_indices(5, &[2, 4]));

        variables
    }

    #[test]
    fn evaluates_union() {
        let expression = parse_expression("A | B").unwrap();
        let result = evaluate(&expression, &create_variables(), 5).unwrap();

        assert_eq!(result.elements(), vec![0, 1, 2, 3, 4]);
    }

    #[test]
    fn evaluates_intersection() {
        let expression = parse_expression("A & B").unwrap();
        let result = evaluate(&expression, &create_variables(), 5).unwrap();

        assert_eq!(result.elements(), vec![2]);
    }

    #[test]
    fn evaluates_complement() {
        let expression = parse_expression("!A").unwrap();
        let result = evaluate(&expression, &create_variables(), 5).unwrap();

        assert_eq!(result.elements(), vec![1, 3]);
    }

    #[test]
    fn evaluates_complex_expression() {
        let expression = parse_expression("A & (B | C)").unwrap();
        let result = evaluate(&expression, &create_variables(), 5).unwrap();

        assert_eq!(result.elements(), vec![2, 4]);
    }

    #[test]
    fn detects_unknown_variable() {
        let expression = parse_expression("D").unwrap();

        assert!(evaluate(&expression, &create_variables(), 5).is_err());
    }
}
