// SPDX-License-Identifier: MIT
// Copyright (C) 2026 Alessandro La Conca

//! What the dictionary is made from, each file from its own makers. Needs curl, gzip and unzip, and
//! git for the test data.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::Res;

pub const SUDACHI_VERSION: &str = "20261015";
const SUDACHI_LEXICON: Download = Download {
    file: "small_lex.zip",
    url: "https://sudachi.s3.amazonaws.com/sudachidict-raw/20261015/small_lex.zip",
    sha256: Some("e14eb78decd7b059218735738a626c618388da3f1faedb62e5509a1ca1657041"),
};
const SUDACHI_COSTS: Download = Download {
    file: "sudachi-small.zip",
    url: "https://sudachi.s3.amazonaws.com/sudachidict/sudachi-dictionary-20261015-small.zip",
    sha256: Some("3206f779eb18f36907211dd106db931a91f23b65d73310360b5de5cbf051c3c5"),
};
// JMdict's licence asks for regular updates, and EDRDG keeps no older files: the newest, at most a day
// old, or the last one downloaded when the server doesn't answer.
const JMDICT: Download = Download { file: "JMdict_e.gz", url: "https://www.edrdg.org/pub/Nihongo/JMdict_e.gz", sha256: None };
const TANAKA: Download = Download { file: "examples.utf.gz", url: "https://www.edrdg.org/pub/Nihongo/examples.utf.gz", sha256: None };

const DAY: Duration = Duration::from_secs(24 * 60 * 60);

pub struct Download {
    pub file: &'static str,
    pub url: &'static str,
    // Without one the file is a .gz that changes, checked by the checksum inside it.
    pub sha256: Option<&'static str>,
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn run(cmd: &mut Command) -> Res<()> {
    let status = cmd.status().map_err(|e| format!("{cmd:?}: {e}"))?;
    if !status.success() {
        return Err(format!("{cmd:?} failed").into());
    }
    Ok(())
}

fn download(url: &str, to: &Path) -> Res<()> {
    eprintln!("downloading {url}");
    // What an earlier run left may be of another day.
    let _ = std::fs::remove_file(to);
    let patience = ["--connect-timeout", "30", "--speed-limit", "1000", "--speed-time", "30", "--retry", "5", "--retry-all-errors"];
    run(Command::new("curl").args(["-fL", "-C", "-"]).args(patience).arg("-o").arg(to).arg(url))
}

/// The file in `dir`, downloaded unless a good one is there.
pub fn fetch(dir: &Path, what: &Download) -> Res<PathBuf> {
    let path = dir.join(what.file);
    let good = |file: &Path| match what.sha256 {
        Some(sum) => std::fs::read(file).ok().is_some_and(|b| hex(&Sha256::digest(&b)) == sum),
        None => file.is_file() && run(Command::new("gzip").arg("-tq").arg(file)).is_ok(),
    };
    let kept = good(&path);
    let age = std::fs::metadata(&path).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok());
    if kept && (what.sha256.is_some() || age.is_some_and(|a| a < DAY)) {
        return Ok(path);
    }
    let part = dir.join(format!("{}.part", what.file));
    match download(what.url, &part) {
        Ok(()) if good(&part) => std::fs::rename(&part, &path)?,
        _ if kept => {
            eprintln!("{}: no good download, so the last one is used, {} days old", what.file, age.unwrap_or_default().as_secs() / 86400)
        }
        Ok(()) => return Err(format!("{} is damaged or doesn't match its checksum", what.file).into()),
        Err(e) => return Err(e),
    }
    Ok(path)
}

/// Everything the dictionary is made from, unpacked in `dir`. Keep the .zip and .gz files there between
/// builds: they are what a build falls back on.
pub fn sources(dir: &Path) -> Res<()> {
    std::fs::create_dir_all(dir)?;
    for (what, file) in [(&SUDACHI_LEXICON, "small_lex.csv"), (&SUDACHI_COSTS, "system_small.dic")] {
        let zip = fetch(dir, what)?;
        run(Command::new("unzip").args(["-qojC"]).arg(&zip).arg(format!("*{file}")).arg("-d").arg(dir))?;
    }
    for (what, file) in [(&JMDICT, "JMdict_e"), (&TANAKA, "examples.utf")] {
        let gz = fetch(dir, what)?;
        run(Command::new("gzip").arg("-dc").arg(&gz).stdout(std::fs::File::create(dir.join(file))?))?;
    }
    Ok(())
}

/// The datasets the parser is measured on, at fixed commits. They are not distributed.
pub fn tests(dir: &Path) -> Res<()> {
    for (folder, repository, commit) in [
        ("ud-GSD", "UniversalDependencies/UD_Japanese-GSD", "c662dc96ed5ee5ac0fc8b5e44261557e431f50e6"),
        ("ud-PUD", "UniversalDependencies/UD_Japanese-PUD", "cf69c5c100e8dfd2439f6e97924188db83ae39d7"),
        ("ichiran", "tshatrov/ichiran", "1106cb6768b8d743ff093e7261e7ce31ce9f0c6d"),
        ("jiten", "Sirush/Jiten", "3183c9fd88f8f17f79c3e4246fb0e2d103b045f7"),
    ] {
        let (to, part) = (dir.join(folder), dir.join(format!("{folder}.part")));
        if to.is_dir() {
            continue;
        }
        let _ = std::fs::remove_dir_all(&part);
        let git = |args: &[&str]| run(Command::new("git").arg("-C").arg(&part).args(args));
        run(Command::new("git").args(["init", "-q", "--object-format=sha1"]).arg(&part))?;
        git(&["fetch", "-q", "--depth", "1", &format!("https://github.com/{repository}"), commit])?;
        git(&["-c", "advice.detachedHead=false", "checkout", "-q", "FETCH_HEAD"])?;
        std::fs::rename(&part, &to)?;
    }
    Ok(())
}
