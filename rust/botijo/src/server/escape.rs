use std::fmt::Write;

fn byte_in(digits: &str) -> Option<u8> {
    let is_hex = digits.bytes().all(|digit| digit.is_ascii_hexdigit());

    is_hex.then(|| u8::from_str_radix(digits, 16).ok()).flatten()
}

/// Writes as a `%` and two digits all but letters, digits and what can stay.
pub(super) fn escape(text: &str, kept: &[u8]) -> String {
    let mut escaped = String::with_capacity(text.len());

    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || kept.contains(&byte) {
            escaped.push(char::from(byte));
        } else {
            let _ = write!(escaped, "%{byte:02X}");
        }
    }

    escaped
}

/// Turns every `%` with its two digits into what it stands for. Any other `%`
/// stays, and then it also says that the text is badly written.
pub(super) fn unescape(text: &str) -> (Vec<u8>, bool) {
    let mut pieces = text.split('%');
    let mut bytes = pieces.next().unwrap_or_default().as_bytes().to_vec();
    let mut is_right = true;

    for piece in pieces {
        if let Some(byte) = piece.get(..2).and_then(byte_in) {
            bytes.push(byte);
            bytes.extend_from_slice(&piece.as_bytes()[2..]);
        } else {
            is_right = false;
            bytes.push(b'%');
            bytes.extend_from_slice(piece.as_bytes());
        }
    }

    (bytes, is_right)
}
