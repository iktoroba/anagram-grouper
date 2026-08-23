# anagram-grouper

Reads a word list and prints every set of words that are anagrams of one
another. Words are lowercased and stripped of punctuation before grouping,
so `Tea`, `tea!` and `EAT` land in the same class.

Built with the Rust standard library only: no crates and no build script.

## Quick start

```sh
cargo build --release
./target/release/anagram examples/words.txt --min-group 2
```

Sample input (`examples/words.txt`):

```
listen
silent
enlist
stone
notes
tones
banana
```

Sample output:

```
act: act, cat, tac
eilnst: enlist, listen, silent
enost: notes, stone, tones
```

`banana` is missing because its class has one member and `--min-group`
defaults to 2.

## Flags

| Flag | Default | Meaning |
| --- | --- | --- |
| `<words.txt>` | required | Path to a UTF-8 file with one word per line. Blank lines are skipped. |
| `--min-group N` | `2` | Only print classes with at least N members. |
| `--min-group=N` | `2` | Same flag in `=` form. |
| `-h`, `--help` | | Print usage and exit 0. |

## Exit codes

| Code | When |
| --- | --- |
| `0` | Groups printed, including the case where nothing matched. |
| `1` | The word list could not be read. |
| `2` | Bad arguments, such as a missing path or `--min-group 0`. |

## How it works

1. Each line is trimmed, non-letters are dropped, and the rest is lowercased.
2. The cleaned word is sorted by character; that string is the class key.
3. Words are bucketed by key in a `BTreeMap`, so output order is stable.
4. Duplicate spellings are ignored, then each class is sorted alphabetically.

## Development

```sh
cargo test
```

Tests live in `tests/grouping.rs` and cover case folding, punctuation
stripping, duplicate removal, and the `--min-group` filter.

Clone it with `git clone https://github.com/iktoroba/anagram-grouper`.
