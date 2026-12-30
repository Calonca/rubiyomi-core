// SPDX-License-Identifier: MIT
// Copyright (C) 2026 Alessandro La Conca

//! `build-words FOLDER [tests]`: downloads what the dictionary is made from into FOLDER/data, builds
//! FOLDER/words.pack and prints its version. With `tests` it also downloads what `measure` and `tune` read.

use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (dir, tests) = match args.as_slice() {
        [d] => (Path::new(d), false),
        [d, t] if t == "tests" => (Path::new(d), true),
        _ => return Err("usage: build-words FOLDER [tests]".into()),
    };
    let data = dir.join("data");
    println!("{}", word_parser_tools::make(&data, &dir.join("words.pack"))?);
    if tests {
        word_parser_tools::download::tests(&data)?;
    }
    Ok(())
}
