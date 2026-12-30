pub struct Entry { pub name: String }

/// Subsequence match, higher is better. Word starts and consecutive letters win.
/// Every possible first letter is tried, so "set" finds the word in "System Settings".
pub fn score(name: &str, query: &str) -> Option<i32> {
    let name: Vec<char> = name.chars().collect();
    let query: Vec<char> =
        query.chars().filter(|c| !c.is_whitespace()).flat_map(char::to_lowercase).collect();
    if query.is_empty() {
        return Some(0);
    }
    let best = (0..name.len()).filter_map(|start| score_from(&name, &query, start)).max()?;
    Some(best * 100 - name.len() as i32)
}

fn score_from(name: &[char], query: &[char], start: usize) -> Option<i32> {
    let same = |a: char, b: char| a.to_lowercase().next() == Some(b);
    if !same(name[start], query[0]) {
        return None;
    }
    let (mut total, mut matched, mut previous) = (0, 0, None);
    for i in start..name.len() {
        if matched == query.len() {
            break;
        }
        if !same(name[i], query[matched]) {
            continue;
        }
        total += 10;
        let word_start = i == 0
            || !name[i - 1].is_alphanumeric()
            || (name[i - 1].is_lowercase() && name[i].is_uppercase());
        if word_start {
            total += 20;
        }
        if i == 0 {
            total += 10;
        }
        if previous.is_some_and(|p| p + 1 == i) {
            total += 25;
        }
        previous = Some(i);
        matched += 1;
    }
    (matched == query.len()).then_some(total)
}

/// Indexes into `entries`, best first. An empty query keeps the alphabetical order.
pub fn search(entries: &[Entry], query: &str, limit: usize) -> Vec<usize> {
    let mut hits: Vec<(i32, usize)> = entries
        .iter()
        .enumerate()
        .filter_map(|(i, e)| score(&e.name, query).map(|s| (s, i)))
        .collect();
    if !query.trim().is_empty() {
        hits.sort_by_key(|&(s, i)| (std::cmp::Reverse(s), i));
    }
    hits.into_iter().take(limit).map(|(_, i)| i).collect()
}

// Inline calculator: + - * / % ^ and brackets.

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
    (parser.at == parser.chars.len() && value.is_finite()).then(|| format_value(value))
}

fn format_value(value: f64) -> String {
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

fn main() {
    const NAMES: [&str; 65] = ["Activity Monitor", "AirPort Utility", "App Store", "Apps", "Audio MIDI Setup", "Automator", "Bluetooth File Exchange", "Books", "Calculator", "Calendar", "Chess", "Clock", "ColorSync Utility", "Console", "Contacts", "Dictionary", "Digital Color Meter", "Disk Utility", "FaceTime", "FindMy", "Font Book", "Freeform", "Games", "Grapher", "Home", "Image Capture", "Image Playground", "iPhone Mirroring", "Journal", "Magnifier", "Mail", "Maps", "Messages", "Migration Assistant", "Mission Control", "Music", "News", "Notes", "Passwords", "Phone", "Photo Booth", "Photos", "Podcasts", "Preview", "Print Center", "QuickTime Player", "Reminders", "Screen Sharing", "Screenshot", "Script Editor", "Shortcuts", "Siri", "Siri AI", "Stickies", "Stocks", "System Information", "System Settings", "Terminal", "TextEdit", "Time Machine", "Tips", "TV", "VoiceMemos", "VoiceOver Utility", "Weather"];
    let e: Vec<Entry> = NAMES.iter().map(|n| Entry { name: n.to_string() }).collect();
    let letters: Vec<char> = "abcdefghijklmnopqrstuvwxyz".chars().collect();
    let mut sum: u64 = 0;
    let mut n: u64 = 0;
    let start = std::time::Instant::now();
    for a in &letters { for b in &letters { for c in &letters {
        let q: String = [*a, *b, *c].iter().collect();
        for i in search(&e, &q, 7) { sum = sum.wrapping_mul(1099511628211).wrapping_add(i as u64 + 1); }
        n += 1;
    } } }
    let took = start.elapsed();
    println!("search {sum}");
    for a in 1..40 { for b in 1..40 { for op in ["+", "-", "*", "/", "%", "^"] {
        let q = format!("{a}.5{op}({b}-3)*2");
        println!("{q} {}", calculate(&q).as_deref().unwrap_or("none"));
    } } }
    eprintln!("search {:.2} us per query", took.as_secs_f64() * 1e6 / n as f64);
}
