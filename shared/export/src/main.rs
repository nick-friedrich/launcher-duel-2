//! Writes the emoji list the Rust launchers use: emoji, tab, everything a search may match.
fn main() {
    for e in emojis::iter().filter(|e| e.unicode_version() < emojis::UnicodeVersion::new(18, 0)) {
        let mut words = e.name().to_lowercase();
        for s in e.shortcodes() {
            words.push('\u{1f}');
            words.push_str(s);
        }
        println!("{}\t{words}", e.as_str());
    }
}
