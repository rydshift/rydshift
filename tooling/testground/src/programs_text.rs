//! Covers: fixtures::program_text.
//! A text statistics program: lines, words, character classes and word frequencies, sorted and
//! rendered as a padded report.

use std::collections::HashMap;
use std::fmt::Write;

#[derive(Debug, Default)]
struct TextStats {
    lines: usize,
    words: usize,
    characters: usize,
    letters: usize,
    digits: usize,
    whitespace: usize,
    punctuation: usize,
    frequencies: HashMap<String, usize>,
}

impl TextStats {
    fn analyze(text: &str) -> Self {
        let mut stats = Self {
            lines: text.lines().count(),
            characters: text.chars().count(),
            ..Self::default()
        };
        for ch in text.chars() {
            if ch.is_alphabetic() {
                stats.letters += 1;
            } else if ch.is_numeric() {
                stats.digits += 1;
            } else if ch.is_whitespace() {
                stats.whitespace += 1;
            } else {
                stats.punctuation += 1;
            }
        }
        for raw_word in text.split_whitespace() {
            let word: String = raw_word
                .trim_matches(|ch: char| !ch.is_alphanumeric())
                .chars()
                .flat_map(char::to_lowercase)
                .collect();
            if !word.is_empty() {
                stats.words += 1;
                *stats.frequencies.entry(word).or_default() += 1;
            }
        }
        stats
    }

    fn sorted_words(&self) -> Vec<(&str, usize)> {
        let mut words: Vec<(&str, usize)> = self
            .frequencies
            .iter()
            .map(|(word, count)| (word.as_str(), *count))
            .collect();
        words.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(right.0)));
        words
    }
}

fn line_summary(text: &str) -> Vec<(usize, String, usize)> {
    text.lines()
        .enumerate()
        .filter_map(|(index, line)| {
            let trimmed = line.trim();
            (!trimmed.is_empty()).then(|| {
                (
                    index + 1,
                    trimmed.to_owned(),
                    trimmed.split_whitespace().count(),
                )
            })
        })
        .collect()
}

fn render_report(stats: &TextStats) -> String {
    let rows = stats.sorted_words();
    let word_width = rows
        .iter()
        .map(|(word, _)| word.chars().count())
        .max()
        .unwrap_or(4)
        .max(4);
    let mut output = String::new();
    writeln!(output, "{:<word_width$} | {:>5}", "word", "count").unwrap();
    writeln!(output, "{:-<word_width$}-+-{:-<5}", "", "").unwrap();
    for (word, count) in rows {
        writeln!(output, "{word:<word_width$} | {count:>5}").unwrap();
    }
    write!(
        output,
        "{:^12} lines={} words={} chars={}",
        "summary", stats.lines, stats.words, stats.characters
    )
    .unwrap();
    output
}

fn initials(name: &str) -> String {
    name.split(['-', ' ', '\t'])
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

fn concordance(text: &str) -> Vec<(String, Vec<usize>)> {
    let mut positions: HashMap<String, Vec<usize>> = HashMap::new();
    for (line_number, line) in text.lines().enumerate() {
        for raw_word in line.split_whitespace() {
            let word: String = raw_word
                .trim_matches(|ch: char| !ch.is_alphanumeric())
                .chars()
                .flat_map(char::to_lowercase)
                .collect();
            if !word.is_empty() {
                let line_numbers = positions.entry(word).or_default();
                if line_numbers.last() != Some(&(line_number + 1)) {
                    line_numbers.push(line_number + 1);
                }
            }
        }
    }
    let mut rows: Vec<_> = positions.into_iter().collect();
    rows.sort_by(|left, right| left.0.cmp(&right.0));
    rows
}

fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let separator = usize::from(!current.is_empty());
        if !current.is_empty() && current.chars().count() + separator + word.chars().count() > width
        {
            lines.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn character_samples(text: &str) -> Vec<(char, &'static str)> {
    text.chars()
        .filter(|ch| !ch.is_whitespace())
        .map(|ch| {
            let class = if ch.is_alphabetic() {
                "letter"
            } else if ch.is_numeric() {
                "number"
            } else if ch.is_ascii_punctuation() {
                "ascii punctuation"
            } else {
                "symbol"
            };
            (ch, class)
        })
        .collect()
}

fn statistics() {
    let text = "  Rust makes systems programming practical.\n\
                Rust makes correctness visible!\n\
                \n\
                Καλημέρα κόσμε — café costs €5.\n\
                Crab 🦀 says: Rust, rust, RUST.  ";
    let stats = TextStats::analyze(text);
    println!(
        "counts lines={} words={} chars={}",
        stats.lines, stats.words, stats.characters
    );
    println!(
        "classes letters={} digits={} spaces={} punctuation={}",
        stats.letters, stats.digits, stats.whitespace, stats.punctuation
    );
    for (number, line, words) in line_summary(text) {
        println!("line {number:>2}: {line:<45} words={words:>2}");
    }
    println!("frequencies\n{}", render_report(&stats));

    for sample in ["Ada Lovelace", "jean-luc picard", "  two   spaces ", "東京"] {
        println!("initials {sample:?} => {:?}", initials(sample));
    }
    let unicode = "naïve café 東京 🦀";
    println!(
        "unicode bytes={} chars={} words={:?}",
        unicode.len(),
        unicode.chars().count(),
        unicode.split_whitespace().collect::<Vec<_>>()
    );
    println!(
        "trim/split {:?}",
        " red, green ,, blue "
            .trim()
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
    );

    let repeated: Vec<_> = concordance(text)
        .into_iter()
        .filter(|(_, lines)| lines.len() > 1)
        .collect();
    println!("repeated concordance {repeated:?}");
    println!(
        "wrapped {:?}",
        wrap_words(
            "Unicode-aware wrapping counts characters, not UTF-8 bytes.",
            18
        )
    );
    println!("character classes {:?}", character_samples("Aé9!?🦀"));
}

pub fn main() {
    statistics();
}
