// Grammable — Copyright (C) 2026 Udaya Lakmal — GPL-3.0-or-later
//
// Offline spelling and grammar checker built into Grammable, using Harper
// (https://github.com/Automattic/harper). Replaces the macOS NSSpellChecker backend.
// Returns the corrected text itself; there is no model chatter to clean.
//
// It only *fixes errors*. Harper also has style rules (expanding "stdin" to
// "standard input", "asap" to "as soon as possible", rewording "very unique"),
// which would surprise someone who asked for a grammar fix, so those kinds are
// left out. Spelling suggestions must be close to the original word, so
// technical words Harper doesn't know ("stdin") aren't replaced with random
// dictionary words ("stain").

use std::sync::{Mutex, OnceLock};

use harper_core::linting::{Lint, LintGroup, LintKind, Linter, Suggestion};
use harper_core::spell::FstDictionary;
use harper_core::{Dialect, Document};

use super::BackendError;

/// Building the dictionary and rules takes about a second in a release build
/// (several in a debug build), so it's done once and kept.
fn linter() -> &'static Mutex<LintGroup> {
    static LINTER: OnceLock<Mutex<LintGroup>> = OnceLock::new();
    LINTER.get_or_init(|| Mutex::new(LintGroup::new_curated(FstDictionary::curated(), Dialect::American)))
}

/// Loads the checker in the background, so the first check is quick.
pub fn warm_up() {
    std::thread::spawn(|| {
        let _ = linter();
    });
}

/// Lint kinds that fix mistakes. Style, word choice, readability, redundancy,
/// regional and miscellaneous suggestions change correct text, so they're skipped.
fn fixes_an_error(kind: LintKind) -> bool {
    matches!(
        kind,
        LintKind::Spelling
            | LintKind::Typo
            | LintKind::Grammar
            | LintKind::Agreement
            | LintKind::Repetition
            | LintKind::Capitalization
            | LintKind::Punctuation
            | LintKind::BoundaryError
            | LintKind::Malapropism
            | LintKind::Eggcorn
            | LintKind::WordOrder
            | LintKind::Usage
    )
}

/// Character edit distance (Levenshtein), case-insensitive.
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.to_lowercase().chars().collect();
    let b: Vec<char> = b.to_lowercase().chars().collect();
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut current = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            let substitution = previous[j] + usize::from(ca != cb);
            current[j + 1] = substitution.min(previous[j + 1] + 1).min(current[j] + 1);
        }
        previous = current;
    }
    previous[b.len()]
}

/// Whether to apply this lint's first suggestion to `original` (the text it
/// covers). `known_term` is true when a style rule recognised the word (e.g.
/// it offers to expand "stdin"), so it isn't a misspelling.
fn accept(lint: &Lint, original: &str, known_term: bool) -> bool {
    if !fixes_an_error(lint.lint_kind) {
        return false;
    }
    let Some(suggestion) = lint.suggestions.first() else { return false };
    let replacement: String = match suggestion {
        Suggestion::ReplaceWith(chars) => chars.iter().collect(),
        Suggestion::Remove | Suggestion::InsertAfter(_) => return true,
        #[allow(unreachable_patterns)]
        _ => return false,
    };
    match lint.lint_kind {
        // A misspelling is a slip of a letter or two. Anything further away is
        // more likely a word Harper doesn't know (a name, a code term).
        LintKind::Spelling => {
            if known_term {
                return false;
            }
            let length = original.chars().count();
            let allowed = if length <= 6 { 1 } else { 2 };
            edit_distance(original, &replacement) <= allowed
        }
        // "stdin" → "std in": splitting an unknown word isn't a fix.
        LintKind::Typo => replacement.replace(' ', "") != original,
        _ => true,
    }
}

pub fn check(text: &str) -> Result<String, BackendError> {
    let document = Document::new_plain_english_curated(text);
    let mut lints = linter().lock().unwrap_or_else(|e| e.into_inner()).lint(&document);
    let source = document.get_source();

    // Words a style rule recognised (abbreviations like "stdin", "asap") are real terms.
    let known_terms: Vec<_> = lints.iter().filter(|l| !fixes_an_error(l.lint_kind)).map(|l| l.span).collect();

    // Apply each accepted lint's first suggestion from the end of the text
    // backwards, skipping overlapping spans so earlier offsets stay valid.
    lints.sort_by_key(|l| std::cmp::Reverse(l.span.start));
    let mut chars: Vec<char> = text.chars().collect();
    let mut last_start = usize::MAX;
    for lint in lints {
        if lint.span.end > last_start || lint.span.end > source.len() {
            continue;
        }
        let original: String = source[lint.span.start..lint.span.end].iter().collect();
        let known_term = known_terms.iter().any(|t| t.start < lint.span.end && lint.span.start < t.end);
        if !accept(&lint, &original, known_term) {
            continue;
        }
        if let Some(suggestion) = lint.suggestions.first() {
            suggestion.apply(lint.span, &mut chars);
            last_start = lint.span.start;
        }
    }
    Ok(chars.into_iter().collect())
}

/// `check` on a worker thread, so a slow first load doesn't block async code.
pub async fn check_async(text: String) -> Result<String, BackendError> {
    tokio::task::spawn_blocking(move || check(&text))
        .await
        .map_err(|e| BackendError::Failed(format!("The built-in checker stopped: {e}")))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixes_a_spelling_mistake() {
        assert_eq!(check("This sentense is short.").unwrap(), "This sentence is short.");
    }

    #[test]
    fn leaves_correct_text_alone() {
        assert_eq!(check("This is a test.").unwrap(), "This is a test.");
    }

    #[test]
    fn removes_repeated_words() {
        assert_eq!(check("Put it on the the table.").unwrap(), "Put it on the table.");
    }

    #[test]
    fn keeps_technical_words_and_abbreviations() {
        let text = "Read the data from stdin, then reply asap.";
        assert_eq!(check(text).unwrap(), text);
    }

    #[test]
    fn does_not_reword_correct_text() {
        let text = "The free gift was a very unique thing.";
        assert_eq!(check(text).unwrap(), text);
    }

    #[test]
    fn edit_distance_counts_changes() {
        assert_eq!(edit_distance("sentense", "sentence"), 1);
        assert_eq!(edit_distance("stdin", "stain"), 1);
        assert_eq!(edit_distance("Teh", "the"), 2);
        assert_eq!(edit_distance("same", "SAME"), 0);
    }
}
