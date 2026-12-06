# Task

# Semantic versions

Implement `Version` and `Req` (a version requirement), both read with `.parse()`.

## Version

`MAJOR.MINOR.PATCH`, optionally followed by `-` and a pre-release: identifiers separated by `.`, each made of ASCII letters,
digits and `-`, not empty. Numbers (the three parts and the pre-release identifiers made only of digits) have no leading
zeros, except `0` itself, and fit in a `u64`. Nothing else is allowed (no spaces, no `+build`).

`Version` has public fields `major`, `minor`, `patch` (`u64`) and `pre` (`Vec<String>`), prints back with `{}` as it was
written, and can be compared and sorted with the semver order:

- by major, minor and patch;
- then a version without pre-release is greater than one with it (`1.0.0-rc.1 < 1.0.0`);
- pre-releases are compared identifier by identifier: two numeric ones as numbers, a numeric one is smaller than one with
  letters, otherwise in ASCII order; when all compared identifiers are equal, the shorter list is smaller.

So `1.0.0-alpha < 1.0.0-alpha.1 < 1.0.0-alpha.beta < 1.0.0-beta < 1.0.0-beta.2 < 1.0.0-beta.11 < 1.0.0-rc.1 < 1.0.0`.

## Requirement

Comparators separated by `,` (spaces around them are allowed), all of which must hold. A comparator is an operator and a
full version: `=`, `>`, `>=`, `<`, `<=`, `~` or `^`; no operator means `^`.

- `~1.2.3` means `>=1.2.3, <1.3.0`;
- `^1.2.3` means `>=1.2.3, <2.0.0`; `^0.2.3` means `>=0.2.3, <0.3.0`; `^0.0.3` means `>=0.0.3, <0.0.4`.

`req.matches(&version)` is true when all comparators hold and, if the version has a pre-release, at least one comparator
is written with a version that has a pre-release and the same major, minor and patch. `req.best(&versions)` returns the
greatest matching version of a slice, or `None`.

## Errors

A wrong version gives `ParseError::Version(text)` and a wrong requirement `ParseError::Req(text)`, with the whole text
that was given. `ParseError` can be compared with `==` and prints as `invalid version: 1.02.3` or `invalid requirement:
>1.0`.


# Editable files

src/lib.rs
```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Req {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Version(String),
    Req(String),
}

impl Req {
    pub fn matches(&self, version: &Version) -> bool {
        todo!()
    }

    pub fn best<'a>(&self, versions: &'a [Version]) -> Option<&'a Version> {
        todo!()
    }
}
```


# Read-only files (for reference, do not edit)

Cargo.toml
```
[package]
name = "semver"
version = "0.1.0"
edition = "2021"
```


Reply with the COMPLETE new content of every file you change.
For each file write its path on its own line, then a fenced code block with the whole file, e.g.

path/to/file.ext
```
...entire file...
```
Only the editable files listed above are used; do not add new files or new dependencies unless the task says so.