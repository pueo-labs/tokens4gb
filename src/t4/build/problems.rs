//! What RGBDS says about a source, as findings with a place and a way out.

use super::super::run::game::advice;
use super::super::run::names::nearest;
use super::super::shelf::report::{Finding, Level};

/// Findings shown at once. The rest usually follows from the first.
const MOST: usize = 12;

/// Read what `rgbasm` or `rgblink` wrote. `known` are the words of the sources,
/// for a name that is almost right.
pub fn read(text: &str, known: &[String]) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    let mut in_macro = false;
    for line in text.lines() {
        let (level, title) = if let Some(title) = after(line, &["error: ", "FATAL: "]) {
            (Level::Error, title)
        } else if let Some(title) = after(line, &["warning: "]) {
            (Level::Warning, title)
        } else {
            if let (Some(finding), Some(place)) = (out.last_mut(), after(line.trim(), &["at "])) {
                (finding.file, finding.line) = place_of(place);
                // Where a macro was used matters. Who included the file does not.
                in_macro = place.contains("::");
            } else if let (Some(finding), Some(place)) =
                (out.last_mut(), after(line.trim(), &["<- "]))
                && finding.area.is_none()
                && in_macro
            {
                finding.area = Some(format!("used at {}", plain_place(place)));
            }
            continue;
        };
        out.push(Finding {
            rule: "gb.assembly".into(),
            level,
            title: title.trim().into(),
            fixes: fix(title, known).map(advice).into_iter().collect(),
            ..Finding::default()
        });
    }
    // Errors first, and the same mistake in a loop once.
    out.sort_by_key(|finding| finding.level != Level::Error);
    out.dedup();
    let more = out.len().saturating_sub(MOST);
    out.truncate(MOST);
    if let Some(last) = out.last_mut().filter(|_| more > 0) {
        last.why = Some(format!("There are {more} more. Mend these first."));
    }
    out
}

fn after<'a>(line: &'a str, heads: &[&str]) -> Option<&'a str> {
    heads.iter().find_map(|head| line.strip_prefix(head))
}

/// `src/a b.inc::macro(12)` is line 12 of `src/a b.inc`.
fn place_of(place: &str) -> (Option<String>, Option<usize>) {
    let place = place.trim();
    let Some((file, line)) = place.strip_suffix(')').and_then(|p| p.rsplit_once('(')) else {
        return (Some(place.into()), None);
    };
    let file = file.split("::").next().unwrap_or(file);
    (Some(file.into()), line.parse().ok())
}

fn plain_place(place: &str) -> String {
    match place_of(place) {
        (Some(file), Some(line)) => format!("{file}:{line}"),
        _ => place.into(),
    }
}

/// The word in the first quotes of an RGBDS message.
fn named(title: &str) -> Option<&str> {
    title.split(['`', '"']).nth(1)
}

fn fix(title: &str, known: &[String]) -> Option<String> {
    let has = |words: &str| title.contains(words);
    if has("Undefined") || has("not defined") || has("syntax error") {
        let close = named(title)
            .and_then(|name| nearest(name, known.iter().map(String::as_str)))
            .filter(|close| Some(*close) != named(title));
        return match close {
            Some(close) => Some(format!("Did you mean {close}?")),
            None if has("syntax") => None,
            None => Some(
                "Nothing in your files has that name. Check the spelling, or include the file that holds it.".into(),
            ),
        };
    }
    let text = if has("$FF00 to $FFFF") {
        "Write the whole address, such as ldh [$FF40], a. For other places use ld."
    } else if has("jr") || has("-128") && has("127") {
        "If this is a jr, the target is too far away for it. Use jp, which reaches every place."
    } else if has("too big")
        || has("Unable to place")
        || has("bigger than the max size")
        || has("greater than last address")
    {
        "This memory is full. Move something into another SECTION, such as a ROMX one, or make it smaller. With a board line such as board mbc5 rom 64K there is more room."
    } else if has("Error opening") || has("Unable to open") || has("No such file") {
        "Names of files are seen from the folder of game.t4, and from the folder of the main file. A picture's files need its art line in game.t4."
    } else {
        return None;
    };
    Some(text.into())
}

/// Labels, constants and macros of a source, for [`read`].
pub fn words(source: &str) -> impl Iterator<Item = String> + '_ {
    source.lines().filter_map(|line| {
        let line = line.split(';').next()?.trim_start();
        let defined = after(line, &["MACRO ", "macro ", "DEF ", "def "]);
        let rest = defined.unwrap_or(line).trim_start();
        let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || "_.#@".contains(c)));
        let (word, rest) = rest.split_at(end.unwrap_or(rest.len()));
        let named = defined.is_some() || rest.starts_with(':');
        (named && !word.is_empty()).then(|| word.into())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_place_and_a_way_out() {
        let known: Vec<String> =
            words("wScore: ds 2\nMACRO wait_line\nDEF SPEED EQU 3\n ld a, b\n; no: x\nMain::\n")
                .collect();
        assert_eq!(known, ["wScore", "wait_line", "SPEED", "Main"]);
        let found = read(
            "warning: Assertion failed: hey [-Wassert]\n    at a b/x y.inc::foo(3)\n    <- main.asm(6)\nerror: Undefined symbol `wScor`\n    at main.asm(7)\nLinking failed with 1 error\nerror: Undefined macro `qqqqqq`\n    at main.asm(9)\n",
            &known,
        );
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].fixes[0].text, "Did you mean wScore?");
        assert_eq!(
            (found[0].file.as_deref(), found[0].line),
            (Some("main.asm"), Some(7))
        );
        assert!(found[1].fixes[0].text.contains("Nothing in your files"));
        assert_eq!(found[2].level, Level::Warning);
        assert_eq!(
            (found[2].file.as_deref(), found[2].line),
            (Some("a b/x y.inc"), Some(3))
        );
        assert_eq!(found[2].area.as_deref(), Some("used at main.asm:6"));
        let many: String = (0..40).map(|i| format!("error: bad {i}\n")).collect();
        let many = read(&many, &[]);
        assert_eq!(many.len(), MOST);
        assert!(many[MOST - 1].why.as_deref().unwrap().contains("28 more"));
        assert!(read("\u{fffd}(((\n at )(\n<- ::", &[]).is_empty());
    }
}
