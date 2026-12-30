use crate::Entry;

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

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(names: &[&str]) -> Vec<Entry> {
        names.iter().map(|n| Entry { name: n.to_string(), path: Default::default(), icon_png: vec![] }).collect()
    }

    #[test]
    fn initials_beat_scattered_letters() {
        let e = entries(&["Privacy Scanner", "Photoshop", "System Settings"]);
        assert_eq!(search(&e, "ss", 7)[0], 2);
    }

    #[test]
    fn a_whole_word_beats_letters_from_two_words() {
        let e = entries(&["Script Editor", "Screenshot", "System Settings"]);
        assert_eq!(search(&e, "set", 7)[0], 2);
    }

    #[test]
    fn prefix_wins_and_misses_drop_out() {
        let e = entries(&["Final Cut Pro", "Safari", "Finder"]);
        assert_eq!(search(&e, "find", 7), vec![2]);
        assert!(search(&e, "zzz", 7).is_empty());
    }

    #[test]
    fn empty_query_lists_everything_up_to_the_limit() {
        let e = entries(&["A", "B", "C"]);
        assert_eq!(search(&e, "", 2), vec![0, 1]);
    }
}
