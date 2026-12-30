//! Inline calculator: + - * / % ^ and brackets.

/// The result as text, or `None` if the query isn't a calculation.
pub fn calculate(query: &str) -> Option<String> {
    let has_operator = query.trim().char_indices().any(|(i, c)| i > 0 && "+-*/%^×÷".contains(c));
    if !has_operator || !query.contains(|c: char| c.is_ascii_digit()) {
        return None;
    }
    let chars: Vec<char> = query
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c { '×' => '*', '÷' => '/', ',' => '.', c => c })
        .collect();
    let mut parser = Parser { chars, at: 0, depth: 0 };
    let value = parser.sum()?;
    (parser.at == parser.chars.len() && value.is_finite()).then(|| format(value))
}

fn format(value: f64) -> String {
    if value != 0.0 && (value.abs() >= 1e15 || value.abs() < 1e-9) {
        return format!("{value:e}");
    }
    let text = format!("{value:.10}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".into() } else { text.into() }
}

struct Parser {
    chars: Vec<char>,
    at: usize,
    depth: usize,
}

impl Parser {
    fn eat(&mut self, options: &str) -> Option<char> {
        let c = *self.chars.get(self.at)?;
        options.contains(c).then(|| {
            self.at += 1;
            c
        })
    }

    fn sum(&mut self) -> Option<f64> {
        let mut value = self.product()?;
        while let Some(op) = self.eat("+-") {
            let right = self.product()?;
            value = if op == '+' { value + right } else { value - right };
        }
        Some(value)
    }

    fn product(&mut self) -> Option<f64> {
        let mut value = self.signed()?;
        while let Some(op) = self.eat("*/%") {
            let right = self.signed()?;
            value = match op { '*' => value * right, '/' => value / right, _ => value % right };
        }
        Some(value)
    }

    fn signed(&mut self) -> Option<f64> {
        self.depth += 1;
        if self.depth > 100 {
            return None;
        }
        let value = if self.eat("-").is_some() { -self.signed()? } else { self.power()? };
        self.depth -= 1;
        Some(value)
    }

    fn power(&mut self) -> Option<f64> {
        let base = self.atom()?;
        if self.eat("^").is_some() { Some(base.powf(self.signed()?)) } else { Some(base) }
    }

    fn atom(&mut self) -> Option<f64> {
        if self.eat("(").is_some() {
            let value = self.sum()?;
            self.eat(")")?;
            return Some(value);
        }
        let start = self.at;
        while self.eat("0123456789.").is_some() {}
        self.chars[start..self.at].iter().collect::<String>().parse().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::calculate;

    #[test]
    fn follows_precedence() {
        for (query, want) in [
            ("2+3*4", "14"), ("(2+3)*4", "20"), ("-2^2", "-4"), ("2^3^2", "512"), ("10/4", "2.5"),
            ("0.1+0.2", "0.3"), ("7 % 4", "3"), ("3*-2", "-6"), ("1920×1080", "2073600"),
        ] {
            assert_eq!(calculate(query).as_deref(), Some(want), "{query}");
        }
    }

    #[test]
    fn ignores_everything_else() {
        for query in ["", "42", "-5", "1/0", "2+", "web-app", "7-zip", "(1+2"] {
            assert_eq!(calculate(query), None, "{query}");
        }
        assert_eq!(calculate(&"(".repeat(100_000)), None);
        assert_eq!(calculate(&format!("1+{}", "(".repeat(100_000))), None);
    }
}
