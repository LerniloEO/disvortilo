# Disvortilo

This is a Rust reimplementation of the Python package `disvortilo`.

## Examples

`parse_detailed` returns a `Result<Vec<Word>, ErrorKind>`. Unlike the Python
package, the Rust version does not return tuples of morphemes: each `Word`
contains the original word and a list of `WordPart`s with flags and inclusive
character offsets.

```rust
use disvortilo::{parse_detailed, rank};

fn main() {
    let options = parse_detailed("malliberejo").unwrap();
    println!("{options:#?}");

    let options = parse_detailed("esperantistino").unwrap();
    let most_likely = rank(options, Some(1));
    println!("{most_likely:#?}");
}
```

For example, parsing `"3an"` has this debug output:

```text
[
    Word {
        original: "3an",
        parts: [
            WordPart {
                flags: NUMBER,
                start: 0,
                end: 0,
            },
            WordPart {
                flags: POS,
                start: 1,
                end: 2,
            },
        ],
    },
]
```
