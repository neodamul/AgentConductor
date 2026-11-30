pub(super) fn target(input: &str) -> Option<(&str, &str)> {
    let input = input.trim_start();
    let (url, suffix) = if let Some(angled) = input.strip_prefix('<') {
        let (url, suffix) = angled.split_once('>')?;
        (url, suffix)
    } else {
        let mut depth = 0;
        let end = input.char_indices().find_map(|(index, ch)| match ch {
            ')' if depth == 0 => Some(index),
            '(' => {
                depth += 1;
                None
            }
            ')' => {
                depth -= 1;
                None
            }
            ch if ch.is_whitespace() => Some(index),
            _ => None,
        })?;
        if depth != 0 {
            return None;
        }
        input.split_at(end)
    };
    if let Some(rest) = suffix.trim_start().strip_prefix(')') {
        return Some((url, rest));
    }
    let title = suffix.trim_start();
    if title.len() == suffix.len() {
        return None;
    }
    let closer = match title.as_bytes().first()? {
        b'"' => '"',
        b'\'' => '\'',
        b'(' => ')',
        _ => return None,
    };
    let mut escaped = false;
    for (index, ch) in title[1..].char_indices() {
        if escaped {
            escaped = false;
        } else if ch == '\\' {
            escaped = true;
        } else if ch == closer {
            return Some((url, title[index + 2..].trim_start().strip_prefix(')')?));
        }
    }
    None
}
