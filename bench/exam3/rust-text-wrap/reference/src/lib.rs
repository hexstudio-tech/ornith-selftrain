fn paragraphs(text: &str) -> Vec<Vec<&str>> {
    let mut out: Vec<Vec<&str>> = vec![];
    let mut cur: Vec<&str> = vec![];
    for line in text.lines() {
        if line.trim().is_empty() {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            cur.extend(line.split_whitespace());
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// The lines of each paragraph, each line as its words.
fn lines(text: &str, width: usize) -> Vec<Vec<Vec<String>>> {
    assert!(width > 0, "width must be positive");
    paragraphs(text)
        .into_iter()
        .map(|words| {
            let mut lines: Vec<Vec<String>> = vec![];
            let mut cur: Vec<String> = vec![];
            let mut len = 0;
            for w in words {
                let n = w.chars().count();
                if !cur.is_empty() && len + 1 + n <= width {
                    len += 1 + n;
                    cur.push(w.to_string());
                    continue;
                }
                if !cur.is_empty() {
                    lines.push(std::mem::take(&mut cur));
                }
                let chars: Vec<char> = w.chars().collect();
                let mut pieces: Vec<String> = chars.chunks(width).map(|c| c.iter().collect()).collect();
                let last = pieces.pop().unwrap();
                lines.extend(pieces.into_iter().map(|p| vec![p]));
                len = last.chars().count();
                cur.push(last);
            }
            lines.push(cur);
            lines
        })
        .collect()
}

fn join(paras: Vec<Vec<String>>) -> Vec<String> {
    let mut out = vec![];
    for (i, p) in paras.into_iter().enumerate() {
        if i > 0 {
            out.push(String::new());
        }
        out.extend(p);
    }
    out
}

pub fn wrap(text: &str, width: usize) -> Vec<String> {
    join(lines(text, width).into_iter().map(|p| p.into_iter().map(|l| l.join(" ")).collect()).collect())
}

pub fn justify(text: &str, width: usize) -> Vec<String> {
    let paras = lines(text, width).into_iter().map(|p| {
        let last = p.len() - 1;
        p.into_iter()
            .enumerate()
            .map(|(i, words)| {
                if i == last || words.len() == 1 {
                    return words.join(" ");
                }
                let chars: usize = words.iter().map(|w| w.chars().count()).sum();
                let gaps = words.len() - 1;
                let (each, extra) = ((width - chars) / gaps, (width - chars) % gaps);
                let mut s = String::new();
                for (j, w) in words.iter().enumerate() {
                    if j > 0 {
                        s += &" ".repeat(each + (j <= extra) as usize);
                    }
                    s += w;
                }
                s
            })
            .collect()
    });
    join(paras.collect())
}
