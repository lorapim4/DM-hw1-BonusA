#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expr {
    Variable(String),
    Union(Box<Expr>, Box<Expr>),
    Intersection(Box<Expr>, Box<Expr>),
    Difference(Box<Expr>, Box<Expr>),
    SymmetricDifference(Box<Expr>, Box<Expr>),
    Complement(Box<Expr>),
}

pub fn parse_expression(input: &str) -> Result<Expr, String> {
    let mut parser = Parser {
        chars: input.chars().collect(),
        position: 0,
    };

    let expression = parser.parse_union()?;
    parser.skip_spaces();

    if parser.position != parser.chars.len() {
        return Err(format!(
            "Unexpected character: {}",
            parser.chars[parser.position]
        ));
    }

    Ok(expression)
}

pub fn collect_variables(expression: &Expr) -> Vec<String> {
    let mut variables = Vec::new();
    collect_variables_recursive(expression, &mut variables);
    variables.sort();
    variables.dedup();
    variables
}

fn collect_variables_recursive(expression: &Expr, variables: &mut Vec<String>) {
    match expression {
        Expr::Variable(name) => {
            variables.push(name.clone());
        }
        Expr::Union(left, right)
        | Expr::Intersection(left, right)
        | Expr::Difference(left, right)
        | Expr::SymmetricDifference(left, right) => {
            collect_variables_recursive(left, variables);
            collect_variables_recursive(right, variables);
        }
        Expr::Complement(inner) => {
            collect_variables_recursive(inner, variables);
        }
    }
}

struct Parser {
    chars: Vec<char>,
    position: usize,
}

impl Parser {
    fn parse_union(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_xor()?;

        loop {
            self.skip_spaces();

            if !self.take('|') {
                break;
            }

            let right = self.parse_xor()?;
            left = Expr::Union(Box::new(left), Box::new(right));
        }

        Ok(left)
    }

    fn parse_xor(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_difference()?;

        loop {
            self.skip_spaces();

            if !self.take('^') {
                break;
            }

            let right = self.parse_difference()?;
            left = Expr::SymmetricDifference(Box::new(left), Box::new(right));
        }

        Ok(left)
    }

    fn parse_difference(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_intersection()?;

        loop {
            self.skip_spaces();

            if !self.take('-') {
                break;
            }

            let right = self.parse_intersection()?;
            left = Expr::Difference(Box::new(left), Box::new(right));
        }

        Ok(left)
    }

    fn parse_intersection(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;

        loop {
            self.skip_spaces();

            if !self.take('&') {
                break;
            }

            let right = self.parse_unary()?;
            left = Expr::Intersection(Box::new(left), Box::new(right));
        }

        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        self.skip_spaces();

        if self.take('!') {
            let expression = self.parse_unary()?;
            return Ok(Expr::Complement(Box::new(expression)));
        }

        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        self.skip_spaces();

        if self.take('(') {
            let expression = self.parse_union()?;
            self.skip_spaces();

            if !self.take(')') {
                return Err("Expected closing parenthesis".to_string());
            }

            return Ok(expression);
        }

        self.parse_variable()
    }

    fn parse_variable(&mut self) -> Result<Expr, String> {
        self.skip_spaces();

        let start = self.position;

        while self.position < self.chars.len() {
            let ch = self.chars[self.position];

            if ch.is_ascii_alphanumeric() || ch == '_' {
                self.position += 1;
            } else {
                break;
            }
        }

        if start == self.position {
            return Err("Expected variable or opening parenthesis".to_string());
        }

        let name: String = self.chars[start..self.position].iter().collect();

        Ok(Expr::Variable(name))
    }

    fn skip_spaces(&mut self) {
        while self.position < self.chars.len() && self.chars[self.position].is_whitespace() {
            self.position += 1;
        }
    }

    fn take(&mut self, expected: char) -> bool {
        if self.position < self.chars.len() && self.chars[self.position] == expected {
            self.position += 1;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Expr, collect_variables, parse_expression};

    #[test]
    fn parses_variable() {
        assert_eq!(
            parse_expression("A").unwrap(),
            Expr::Variable("A".to_string())
        );
    }

    #[test]
    fn parses_union() {
        assert!(matches!(
            parse_expression("A | B").unwrap(),
            Expr::Union(_, _)
        ));
    }

    #[test]
    fn parses_intersection() {
        assert!(matches!(
            parse_expression("A & B").unwrap(),
            Expr::Intersection(_, _)
        ));
    }

    #[test]
    fn parses_complement() {
        assert!(matches!(
            parse_expression("!A").unwrap(),
            Expr::Complement(_)
        ));
    }

    #[test]
    fn parses_parentheses() {
        assert!(matches!(
            parse_expression("A & (B | C)").unwrap(),
            Expr::Intersection(_, _)
        ));
    }

    #[test]
    fn respects_priority() {
        let expression = parse_expression("A | B & C").unwrap();

        assert!(matches!(
            expression,
            Expr::Union(_, right) if matches!(*right, Expr::Intersection(_, _))
        ));
    }

    #[test]
    fn rejects_invalid_expression() {
        assert!(parse_expression("A &").is_err());
    }

    #[test]
    fn collects_variables() {
        let expression = parse_expression("A | B").unwrap();

        assert_eq!(
            collect_variables(&expression),
            vec!["A".to_string(), "B".to_string()]
        );
    }

    #[test]
    fn collects_variables_from_nested_expression() {
        let expression = parse_expression("A & (B | C)").unwrap();

        assert_eq!(
            collect_variables(&expression),
            vec!["A".to_string(), "B".to_string(), "C".to_string()]
        );
    }

    #[test]
    fn removes_duplicate_variables() {
        let expression = parse_expression("A | B | A | C | B").unwrap();

        assert_eq!(
            collect_variables(&expression),
            vec!["A".to_string(), "B".to_string(), "C".to_string()]
        );
    }
}
