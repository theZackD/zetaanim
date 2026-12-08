use std::collections::BTreeSet;

pub(super) fn first_free(taken: &BTreeSet<String>, name: impl Fn(usize) -> String) -> String {
    let mut index = 0;
    loop {
        let candidate = name(index);
        if !taken.contains(&candidate) {
            break candidate;
        }
        index += 1;
    }
}

pub(super) fn point_name(index: usize) -> String {
    let letter = char::from(b'A' + (index % 26) as u8);
    let round = index / 26;
    if round == 0 {
        letter.to_string()
    } else {
        format!("{letter}{round}")
    }
}

pub(super) fn segment_name(start: &str, end: &str, index: usize) -> String {
    if index == 0 {
        format!("[{start}{end}]")
    } else {
        format!("[{start}{end}]{}", index + 1)
    }
}

pub(super) fn circle_name(index: usize) -> String {
    format!("c{}", index + 1)
}

#[cfg(test)]
mod tests;
