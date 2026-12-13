use super::*;
fn digits(text: &str) -> (Option<u32>, usize) {
    let len = text.bytes().take_while(u8::is_ascii_digit).count();
    (text[..len].parse().ok(), len)
}

/// The identifier that starts exactly at `text`, and its length.
pub(super) fn id_at(text: &str) -> Option<(Id, usize)> {
    KINDS.iter().find_map(|(kind, _)| {
        let rest = text.strip_prefix(kind)?.strip_prefix('-')?;
        match digits(rest) {
            (Some(n), len) if !rest[len..].starts_with(|c: char| c.is_alphanumeric()) => {
                Some(((*kind, n), kind.len() + 1 + len))
            }
            _ => None,
        }
    })
}

/// Every identifier cited in `line`, with ranges (`UC-44–48`, `R-55–R-59`) and slash lists
/// (`SF-04/06/07`) expanded.
pub(super) fn cited(line: &str) -> Vec<Id> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < line.len() {
        let before = line[..i].chars().next_back();
        let boundary = !before.is_some_and(|c| c.is_alphanumeric() || c == '-');
        let Some(((kind, first), len)) = boundary.then(|| id_at(&line[i..])).flatten() else {
            i += line[i..].chars().next().unwrap().len_utf8();
            continue;
        };
        out.push((kind, first));
        i += len;
        let rest = &line[i..];
        if let Some(range) = rest.strip_prefix('–').or_else(|| rest.strip_prefix('-')) {
            let range = range
                .strip_prefix(kind)
                .and_then(|r| r.strip_prefix('-'))
                .unwrap_or(range);
            if let (Some(last), len) = digits(range)
                && last > first
                && last - first < 60
                && !range[len..]
                    .starts_with(['-', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9'])
            {
                out.extend((first + 1..=last).map(|n| (kind, n)));
                i = line.len() - range.len() + len;
            }
        }
        while let Some(more) = line[i..].strip_prefix('/') {
            match digits(more) {
                (Some(n), len) => {
                    out.push((kind, n));
                    i += 1 + len;
                }
                _ => break,
            }
        }
    }
    out
}

/// Identifiers a heading defines: the ones it starts with (`### FR-46 / NFR-21 …`).
pub(super) fn heading_ids(line: &str) -> Vec<Id> {
    let mut rest = line.trim_start_matches('#').trim_start();
    rest = rest.strip_prefix("Driver ").unwrap_or(rest);
    let mut ids = Vec::new();
    while let Some((id, len)) = id_at(rest) {
        ids.push(id);
        let after = rest[len..].trim_start();
        match after.strip_prefix('/') {
            Some(next) => rest = next.trim_start(),
            None => break,
        }
    }
    ids
}

/// Identifiers a paragraph or list item defines (`FR-47: …`, `- BG-07 (R-18): …`).
pub(super) fn paragraph_ids(line: &str) -> Vec<Id> {
    let starts = std::iter::once(line.strip_prefix("- ").unwrap_or(line))
        .chain(line.match_indices(". ").map(|(at, _)| &line[at + 2..]));
    starts
        .filter_map(|text| {
            let (id, len) = id_at(text)?;
            let rest = &text[len..];
            let rest = match rest.strip_prefix(" (") {
                Some(inner) => &inner[inner.find(')')? + 1..],
                None => rest,
            };
            rest.starts_with(": ").then_some(id)
        })
        .collect()
}
