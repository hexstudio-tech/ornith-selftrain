use anyhow::Error;

/// While using `&[&str]` to handle flags is convenient for exercise purposes,
/// and resembles the output of [`std::env::args`], in real-world projects it is
/// both more convenient and more idiomatic to contain runtime configuration in
/// a dedicated struct. Therefore, we suggest that you do so in this exercise.
///
/// [`std::env::args`]: https://doc.rust-lang.org/std/env/fn.args.html
#[derive(Debug)]
pub struct Flags {
    line_numbers: bool,
    files_with_matches: bool,
    ignore_case: bool,
    invert_match: bool,
    match_entire_line: bool,
}

impl Flags {
    pub fn new(flags: &[&str]) -> Self {
        let mut parsed = Flags {
            line_numbers: false,
            files_with_matches: false,
            ignore_case: false,
            invert_match: false,
            match_entire_line: false,
        };

        for flag in flags {
            for c in flag.chars() {
                match c {
                    'n' => parsed.line_numbers = true,
                    'l' => parsed.files_with_matches = true,
                    'i' => parsed.ignore_case = true,
                    'v' => parsed.invert_match = true,
                    'x' => parsed.match_entire_line = true,
                    _ => {}
                }
            }
        }

        parsed
    }
}

pub fn grep(pattern: &str, flags: &Flags, files: &[&str]) -> Result<Vec<String>, Error> {
    let mut matches: Vec<String> = Vec::new();

    for file in files {
        let content = std::fs::read_to_string(file)?;
        let mut file_has_match = false;

        for (index, line) in content.lines().enumerate() {
            let matched = matches_line(line, pattern, flags);
            let included = if flags.invert_match { !matched } else { matched };

            if included {
                file_has_match = true;

                if flags.files_with_matches {
                    continue;
                }

                let mut output = String::new();

                if files.len() > 1 {
                    output.push_str(file);
                    output.push(':');
                }

                if flags.line_numbers {
                    output.push_str(&((index + 1).to_string()));
                    output.push(':');
                }

                output.push_str(line);

                matches.push(output);
            }
        }

        if flags.files_with_matches && file_has_match {
            matches.push(file.to_string());
        }
    }

    Ok(matches)
}

fn matches_line(line: &str, pattern: &str, flags: &Flags) -> bool {
    if flags.ignore_case {
        let haystack = line.to_lowercase();
        let needle = pattern.to_lowercase();

        if flags.match_entire_line {
            haystack == needle
        } else {
            haystack.contains(&needle)
        }
    } else if flags.match_entire_line {
        line == pattern
    } else {
        line.contains(pattern)
    }
}
