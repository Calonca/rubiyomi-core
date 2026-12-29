# Rubiyomi core

Japanese text tools shared by the Rubiyomi apps, in Rust.

- `crates/word-parser` finds the words of a Japanese text: for each its place, dictionary form, reading in this
  sentence, inflection and JMdict entry. It has no dependencies, works offline, and builds for desktop,
  Android and WebAssembly.
- `crates/word-parser-tools` builds the parser's dictionary, tries the parser from the command line, and
  tunes and measures it.

[docs/word-parser.md](docs/word-parser.md) explains how the parser works, how accurate it is and what it gets wrong.

## Example

The crates are not on crates.io. In `Cargo.toml`:

```toml
word-parser = { git = "https://github.com/Calonca/rubiyomi-core", tag = "v0.1.0" }
```

```rust
use word_parser::{Parser, pack::Pack};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let parser = Parser::new(Pack::load(std::fs::read("words.pack")?)?)?;
    for word in parser.words("友達に食べさせられなかった") {
        let meaning = word.entry.and_then(|e| parser.pack.gloss(e).lines().next()).unwrap_or_default();
        println!("{} [{}] {}: {}", word.lemma, word.lemma_reading, word.inflection.join(", "), meaning);
    }
    Ok(())
}
```

prints

```
友達 [ともだち] : friend; companion
に [に] : at; in; on
食べる [たべる] causative, passive, negative, past: to eat
```

Places in the text are counted in UTF-16 units, as in Java and JavaScript.

## Dictionary

The parser reads one file, `words.pack` (37 MB, or 10 MB compressed with xz). It is not in this repository:

```sh
cargo run --release -p word-parser-tools --bin build-words target/dict
```

This downloads JMdict, the Tanaka corpus and SudachiDict's small dictionary into `target/dict/data`, and builds
`target/dict/words.pack`. It needs `curl`, `gzip` and `unzip`. SudachiDict is fixed, with its checksum. JMdict and
the corpus are the newest, at most a day old; when their server does not answer, the last good download in the
folder is used. A build script can call `word_parser_tools::make` instead.

## Licences

The code is under the [MIT licence](LICENSE). The rules for inflected words, in `crates/word-parser/rules`, come from
[JL](https://github.com/rampaa/JL) and [Nazeka](https://github.com/wareya/nazeka) and are under the Apache License 2.0.

`words.pack` is made from JMdict (CC BY-SA 4.0, © Electronic Dictionary Research and Development Group), SudachiDict
(Apache-2.0, with parts of UniDic under a BSD licence), the Tanaka corpus (CC BY 2.0 FR) and those rules. Whoever
distributes it must name them: see [THIRD_PARTY_NOTICES.txt](THIRD_PARTY_NOTICES.txt).
