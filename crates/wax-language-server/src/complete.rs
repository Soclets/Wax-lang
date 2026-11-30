//! Suggestions as a script is typed (D194): what exists where the cursor is, each marked with its kind, what fits
//! first and nothing left out. Only the dropdown suggests: nothing is written into the line for Tab (D198).

use crate::analysis::{Analysis, BUILT_IN_MEMBERS, Kind};
use crate::json::Json;
use crate::text::{self, Piece};

/// LSP's completion kinds, chosen so each of Wax's kinds of name gets its own mark and colour (D7, D194).
fn lsp_kind(kind: Kind) -> u32 {
    match kind {
        Kind::Variable
        | Kind::MutVariable
        | Kind::Counter
        | Kind::Item
        | Kind::Position
        | Kind::CaseValue
        | Kind::Parameter => 6,
        Kind::Procedure | Kind::Door | Kind::BuiltIn => 3,
        Kind::Method => 2,
        Kind::Narrowing => 4,
        Kind::Record => 22,
        Kind::OneOf => 13,
        Kind::Case => 20,
        Kind::Field => 5,
    }
}

struct Suggestion {
    label: String,
    kind: u32,
    detail: String,
    fits: bool,
    insert: Option<String>,
}

fn item(suggestion: Suggestion) -> Json {
    let mut members = vec![
        ("label".to_owned(), Json::from(suggestion.label.clone())),
        ("kind".to_owned(), suggestion.kind.into()),
        ("detail".to_owned(), suggestion.detail.into()),
        // trace: D194. What fits goes first; the rest follows in the same list, by name.
        ("sortText".to_owned(), format!("{}{}", u8::from(!suggestion.fits), suggestion.label).into()),
    ];
    if let Some(insert) = suggestion.insert {
        // A snippet, so a call's cursor lands inside its brackets.
        let snippet = insert.contains("$0");
        members.push(("insertText".to_owned(), insert.into()));
        if snippet {
            members.push(("insertTextFormat".to_owned(), 2u32.into()));
        }
    }
    Json::Object(members)
}

/// The type wanted where the cursor is, when it's known: after `name = ` with `name` a name of a known type.
fn wanted_type(analysis: &Analysis, line: u32, before: &str) -> Option<String> {
    let (left, _) = before.rsplit_once(" = ")?;
    let target = left.trim().trim_start_matches("mut ").trim_start_matches("unused ");
    let (name, written) = target.split_once(": ").map_or((target, None), |(name, written)| (name, Some(written)));
    if let Some(written) = written.filter(|written| !written.contains('_')) {
        return Some(written.to_owned());
    }
    analysis
        .definitions
        .iter()
        .find(|definition| {
            definition.kind.is_name()
                && definition.name == name
                && definition.reach.is_some_and(|(from, to)| from <= line && line <= to)
        })
        .and_then(|definition| definition.type_text.clone())
}

/// The suggestions for a place, counting lines and characters from 0.
#[must_use]
pub fn completions(analysis: &Analysis, line: u32, character: u32) -> Json {
    let lines = text::lines(&analysis.text);
    let written = lines.get(line as usize).copied().unwrap_or("");
    let before: String = written.chars().take(character as usize).collect();
    let typed_from = before.rfind(|letter: char| !(letter.is_alphanumeric() || letter == '_')).map_or(0, |at| at + 1);
    let head = before.get(..typed_from).unwrap_or("");
    // A word already followed by `(`, as when one is changed in place, keeps its brackets.
    let bracketed =
        written.chars().skip(character as usize).find(|letter| !(letter.is_alphanumeric() || *letter == '_'))
            == Some('(');
    let mut suggestions = Vec::new();
    if let Some(receiver) = head.strip_suffix('.') {
        members(analysis, line, receiver, &mut suggestions);
        if bracketed {
            for suggestion in &mut suggestions {
                suggestion.insert = None;
            }
        }
    } else if let Some(place) = type_place(head) {
        types(analysis, place, &mut suggestions);
    } else {
        let wanted = wanted_type(analysis, line, head);
        in_reach(analysis, line, wanted.as_deref(), bracketed, &mut suggestions);
        call_labels(analysis, line, head, &mut suggestions);
    }
    Json::List(suggestions.into_iter().map(item).collect())
}

/// A place where a type is written, not a value.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TypePlace {
    /// After a name made on its own line, as `hp: `, where `_` is the type Wax assumes (D209).
    Making,
    /// Anywhere else a type goes: after `->`, a parameter's `:`, or inside `< >`.
    Other,
}

/// Whether the cursor is where a type is written: after `->`, after a parameter's `:` in a procedure's first line,
/// after a name's `:` at a line's start, as a making line or a record's field writes it, or inside `< >`.
fn type_place(head: &str) -> Option<TypePlace> {
    let trimmed = head.trim_end();
    if trimmed.ends_with("->") {
        return Some(TypePlace::Other);
    }
    // Inside `< >` still open, right after a type's name, as `List<` or `Dict<key: Text, value: `: a comparison's `<`
    // always has a space before it (D63).
    if head.matches('<').count() > head.matches('>').count()
        && let Some(open) = head.rfind('<')
        && head.get(..open).is_some_and(|before| before.ends_with(|letter: char| letter.is_ascii_alphanumeric()))
        && !head.get(open..).is_some_and(|after| after.contains(['(', '"']))
    {
        return Some(TypePlace::Other);
    }
    let before_colon = trimmed.strip_suffix(':')?;
    let name_starts =
        before_colon.rfind(|letter: char| !(letter.is_alphanumeric() || letter == '_')).map_or(0, |at| at + 1);
    let rest = before_colon.get(..name_starts).unwrap_or("");
    let at_start = rest.trim().is_empty() || matches!(rest.trim(), "mut" | "unused" | "mut unused" | "unused mut");
    if at_start {
        return Some(TypePlace::Making);
    }
    // A parameter in a procedure's first line: `proc heal[amount: `, not a record's value as `Enemy[hp: `.
    let first = head.trim_start();
    let opens_procedure = ["proc ", "proc.", "fam."].iter().any(|start| first.starts_with(start))
        && head.matches('[').count() > head.matches(']').count()
        && !head.contains('(');
    opens_procedure.then_some(TypePlace::Other)
}

/// trace: D194, D209. Where a type is written, the dropdown has types: Wax's own, the script's and the host's
/// records and `one_of`s, and `_` where a name is made.
fn types(analysis: &Analysis, place: TypePlace, suggestions: &mut Vec<Suggestion>) {
    for (name, what) in [
        ("Int", "a whole number"),
        ("Float", "a number with a fraction"),
        ("Bool", "`true` or `false`"),
        ("Text", "text"),
        ("List", "a list of items, as `List<Text>`"),
        ("Dict", "a dictionary, as `Dict<key: Text, value: Int>`"),
        ("Maybe", "a value that may be missing, as `Maybe<Int>`"),
        ("Array", "a list of a fixed length, as `Array<Int>[len: 3]`"),
        ("HugeInt", "a whole number of any size"),
        ("Decimal", "an exact decimal number"),
        ("HugeDecimal", "an exact decimal number of any size"),
    ] {
        suggestions.push(Suggestion {
            label: name.to_owned(),
            kind: 25,
            detail: what.to_owned(),
            fits: true,
            insert: None,
        });
    }
    for definition in
        analysis.definitions.iter().filter(|definition| matches!(definition.kind, Kind::Record | Kind::OneOf))
    {
        if suggestions.iter().any(|known| known.label == definition.name) {
            continue;
        }
        suggestions.push(Suggestion {
            label: definition.name.clone(),
            kind: lsp_kind(definition.kind),
            detail: definition.first_line.clone().unwrap_or_else(|| definition.kind.word().to_owned()),
            fits: true,
            insert: None,
        });
    }
    if place == TypePlace::Making {
        suggestions.push(Suggestion {
            label: "_".to_owned(),
            kind: 25,
            detail: "the type Wax assumes from the value".to_owned(),
            fits: true,
            insert: None,
        });
    }
}

/// After a `.`: a value's fields, methods and its type's members, a word's narrowings, a type's cases (D194).
fn members(analysis: &Analysis, line: u32, receiver: &str, suggestions: &mut Vec<Suggestion>) {
    let spans = text::scan(receiver);
    let path = spans
        .iter()
        .rev()
        .take_while(|span| {
            span.piece == Piece::Word || (span.piece == Piece::Symbol && text::piece_text(receiver, **span) == ".")
        })
        .collect::<Vec<_>>();
    let start = path.last().map_or(0, |span| span.start);
    let written: String = receiver.chars().skip(start as usize).collect();
    // A word's narrowings, as `show_msg.` gives `show_msg.same_line` (D13).
    let prefix = format!("{written}.");
    for definition in &analysis.definitions {
        if definition.kind.is_procedure() && definition.name.starts_with(&prefix) {
            let rest = definition.name.get(prefix.len()..).unwrap_or("");
            suggestions.push(Suggestion {
                label: rest.to_owned(),
                kind: lsp_kind(Kind::Narrowing),
                detail: definition.first_line.clone().unwrap_or_else(|| definition.name.clone()),
                fits: false,
                insert: Some(call(rest, takes_values(definition, 0))),
            });
        }
    }
    let first_word = written.split('.').next().unwrap_or("");
    let owner = analysis
        .definitions
        .iter()
        .find(|definition| {
            definition.kind.is_name()
                && definition.name == written
                && definition.reach.is_some_and(|(from, to)| from <= line && line <= to)
        })
        .and_then(|definition| definition.type_text.clone())
        .or_else(|| {
            analysis
                .definitions
                .iter()
                .find(|definition| definition.kind == Kind::OneOf && definition.name == first_word)
                .map(|definition| definition.name.clone())
        });
    let Some(owner) = owner else { return };
    let base = owner.split(['<', '[']).next().unwrap_or(&owner).to_owned();
    for definition in &analysis.definitions {
        if matches!(definition.kind, Kind::Field | Kind::Method | Kind::Case)
            && definition.owner.as_deref() == Some(base.as_str())
        {
            let insert = (definition.kind == Kind::Method).then(|| call(&definition.name, takes_values(definition, 1)));
            suggestions.push(Suggestion {
                label: definition.name.clone(),
                kind: lsp_kind(definition.kind),
                detail: definition.type_text.clone().map_or_else(
                    || definition.kind.word().to_owned(),
                    |type_text| format!("{}: {type_text}", definition.name),
                ),
                fits: false,
                insert,
            });
        }
    }
    for (type_name, member, what) in BUILT_IN_MEMBERS {
        if type_name == base {
            // `len` is read, as `bag.len`; the rest are called.
            let insert = (member != "len").then(|| call(member, true));
            suggestions.push(Suggestion {
                label: member.to_owned(),
                kind: lsp_kind(Kind::Method),
                detail: what.to_owned(),
                fits: false,
                insert,
            });
        }
    }
}

/// Everything that can be named where the cursor is: the names in reach, the procedures, the doors, the built-ins
/// and the types, with what has the wanted type first (D194).
fn in_reach(analysis: &Analysis, line: u32, wanted: Option<&str>, bracketed: bool, suggestions: &mut Vec<Suggestion>) {
    for definition in &analysis.definitions {
        let reachable = match definition.kind {
            kind if kind.is_name() => {
                definition.reach.is_some_and(|(from, to)| from <= line && line <= to)
                    && definition.spot.is_some_and(|spot| {
                        spot.line < line
                            || matches!(kind, Kind::Parameter | Kind::Counter | Kind::Item | Kind::Position)
                    })
            }
            Kind::Procedure | Kind::Narrowing | Kind::Door | Kind::BuiltIn | Kind::Record | Kind::OneOf => true,
            _ => false,
        };
        if !reachable || suggestions.iter().any(|known| known.label == definition.name) {
            continue;
        }
        let fits = wanted.is_some_and(|wanted| definition.type_text.as_deref() == Some(wanted));
        let detail = match (&definition.first_line, &definition.type_text) {
            (Some(first), _) if !definition.kind.is_name() => first.clone(),
            (_, Some(type_text)) => format!("{}: {type_text}", definition.name),
            _ => definition.note.clone().unwrap_or_else(|| definition.kind.word().to_owned()),
        };
        // trace: D60. A procedure, door or built-in is only ever called, so it comes with its `()`.
        let callable = matches!(definition.kind, Kind::Procedure | Kind::Narrowing | Kind::Door | Kind::BuiltIn);
        let insert = (callable && !bracketed).then(|| call(&definition.name, takes_values(definition, 0)));
        suggestions.push(Suggestion {
            label: definition.name.clone(),
            kind: lsp_kind(definition.kind),
            detail,
            fits,
            insert,
        });
    }
}

/// A call's text, with the cursor inside its brackets when it takes values, and after them when it takes none.
fn call(name: &str, takes_values: bool) -> String {
    if takes_values { format!("{name}($0)") } else { format!("{name}()$0") }
}

/// Whether calling it takes values, beyond the first `skipped` (a method's own value): its first line has more
/// parameters than that. A built-in with no first line takes values.
fn takes_values(definition: &crate::analysis::Definition, skipped: usize) -> bool {
    let Some(first) = &definition.first_line else { return definition.kind == Kind::BuiltIn };
    let Some(open) = first.find('[') else { return false };
    let mut depth = 0i32;
    let mut parameters = 1usize;
    let mut empty = true;
    for letter in first.get(open + 1..).unwrap_or("").chars() {
        match letter {
            '[' | '<' | '(' => depth += 1,
            ']' if depth == 0 => break,
            ']' | '>' | ')' => depth -= 1,
            ',' if depth == 0 => parameters += 1,
            _ => {}
        }
        if !letter.is_whitespace() {
            empty = false;
        }
    }
    !empty && parameters > skipped
}

/// Inside a call's brackets: the labels its procedure or door takes, as `by: ` (D41, D194).
fn call_labels(analysis: &Analysis, line: u32, head: &str, suggestions: &mut Vec<Suggestion>) {
    let mut depth = 0i32;
    let mut open_at = None;
    for (index, character) in head.char_indices().rev() {
        match character {
            ')' | ']' => depth += 1,
            '(' if depth == 0 => {
                open_at = Some(index);
                break;
            }
            '(' | '[' => depth -= 1,
            _ => {}
        }
    }
    let Some(open_at) = open_at else { return };
    let called: String = head
        .get(..open_at)
        .unwrap_or("")
        .chars()
        .rev()
        .take_while(|letter| letter.is_alphanumeric() || *letter == '_' || *letter == '.')
        .collect::<Vec<char>>()
        .into_iter()
        .rev()
        .collect();
    let Some(definition) =
        analysis.definitions.iter().find(|definition| definition.kind.is_procedure() && definition.name == called)
    else {
        return;
    };
    let _ = line;
    for label in definition.labels.iter().flatten() {
        suggestions.push(Suggestion {
            label: format!("{label}:"),
            kind: 10,
            detail: format!("a label of `{called}`"),
            fits: true,
            insert: Some(format!("{label}: ")),
        });
    }
}
