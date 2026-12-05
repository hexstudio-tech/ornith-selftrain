pub fn encode(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut result = String::new();
    let mut i = 0;

    while i < chars.len() {
        let current = chars[i];
        let mut count = 1;

        while i + count < chars.len() && chars[i + count] == current {
            count += 1;
        }

        if count > 1 {
            result.push_str(&count.to_string());
        }
        result.push(current);
        i += count;
    }

    result
}

pub fn decode(source: &str) -> String {
    let chars: Vec<char> = source.chars().collect();
    let mut result = String::new();
    let mut i = 0;

    while i < chars.len() {
        let mut count_str = String::new();

        while i < chars.len() && chars[i].is_ascii_digit() {
            count_str.push(chars[i]);
            i += 1;
        }

        if i < chars.len() {
            let count: usize = if count_str.is_empty() {
                1
            } else {
                count_str.parse().unwrap()
            };
            let ch = chars[i];
            for _ in 0..count {
                result.push(ch);
            }
            i += 1;
        }
    }

    result
}
