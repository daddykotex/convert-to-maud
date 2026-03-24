use anyhow::Result;
use clap::Parser;
use html2maud::*;
use std::{
    collections::VecDeque,
    fs::{self, canonicalize, create_dir_all, read, read_dir},
    path::{PathBuf, absolute},
    str::from_utf8,
};

/// Options for the CLI
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Path to a directory with HTML files
    #[arg(short, long)]
    path: PathBuf,

    /// Path to a directory to write the templates in
    /// The directory must exist and be empty
    #[arg(short, long)]
    output: PathBuf,
}

/// This projects aims to be a simple experimentation project for me.
/// I don't recommend using that in production, but do whatever you want.
///
/// Runs a program that recursively traverse a directory to transform any `html`
/// file it finds and transforms it into a maud template.
#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let absolute_input_path = canonicalize(absolute(args.path)?)?;
    let absolute_output_path = canonicalize(absolute(args.output)?)?;

    validate_path(&absolute_input_path);
    validate_output_path(&absolute_output_path);

    transform_all(absolute_input_path, absolute_output_path).await?;

    Ok(())
}

fn validate_path(path: &PathBuf) {
    assert!(
        path.exists(),
        "The provided path does not exists or is not readable: {}.",
        path.display()
    );
    assert!(path.is_dir(), "The provided path is not a directory.");
}

fn validate_output_path(path: &PathBuf) {
    assert!(
        path.exists(),
        "The provided output path does not exists or is not readable: {}.",
        path.display()
    );
    assert!(
        path.is_dir(),
        "The provided output path is not a directory.",
    );
    assert!(
        is_empty(&path).unwrap_or(false),
        "The provided output path is not empty",
    );
}

/// Find all HTML files inside of @input and call `transform` on it.
async fn transform_all(input: PathBuf, output: PathBuf) -> Result<()> {
    let files = all_files(input.clone());

    for file in files {
        if file.extension() != Some("html".as_ref()) {
            continue;
        }
        if let Ok(relative_to_root) = relative_from(&input, &file) {
            let relative_target_file = relative_to_root.with_extension("rs");
            let target_file = output.join(relative_target_file);

            transform(&file, &target_file)?
        }
    }

    Ok(())
}

/// Gives the relative path from p2 on p1.
/// p1 and p2 must be absolute path and they must be normalized (no `../`).
/// Eg:
///     p1 = /foo/bar
///     p2 = /foo/bar/baz
///
///     res = /baz
fn relative_from(p1: &PathBuf, p2: &PathBuf) -> Result<PathBuf> {
    let mut p1_parts = p1.components();
    let p2_parts = p2.components();

    let mut res = PathBuf::with_capacity(p2.capacity());

    let mut still_match = true;

    for p2p in p2_parts {
        if let Some(p1p) = p1_parts.next() {
            if p1p != p2p {
                still_match = false;
            }
        } else {
            still_match = false;
        }

        if !still_match {
            res.push(p2p);
        }
    }

    Ok(res)
}

fn transform(input: &PathBuf, output: &PathBuf) -> Result<()> {
    let content = read(input)?;
    let content = from_utf8(&content)?;

    let maud = html2maud(content);

    make_directories_if_needed(output)?;
    fs::write(output, maud.as_bytes())?;

    Ok(())
}

fn make_directories_if_needed(path: &PathBuf) -> Result<()> {
    if let Some(parent) = path.parent() {
        let exists = parent.try_exists()?;
        if !exists {
            create_dir_all(parent)?;
        }
        Ok(())
    } else {
        anyhow::bail!("No parent folder available.")
    }
}

fn is_empty(path: &PathBuf) -> Result<bool> {
    let read = read_dir(path)?;
    let count = read.count();
    Ok(count <= 0)
}

fn all_files(root: PathBuf) -> Vec<PathBuf> {
    let compare_root = root.clone();

    let mut to_read: VecDeque<PathBuf> = VecDeque::new();
    to_read.push_back(root);

    let mut read: Vec<PathBuf> = Vec::new();

    while let Some(path) = to_read.pop_front() {
        if !path.exists() {
            continue;
        }

        if path.is_file() {
            read.push(path);
            continue;
        }

        if let Ok(rd) = read_dir(&path) {
            for maybe_entry in rd {
                if let Ok(entry) = maybe_entry {
                    let sub_path = entry.path();
                    if sub_path != compare_root {
                        to_read.push_back(entry.path());
                    }
                }
            }
        }
    }

    read
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::{relative_from};

    fn _test_relative_from(p1: &PathBuf, p2: &PathBuf, expected: PathBuf) {
        let result = relative_from(p1, p2);
        assert_eq!(result.unwrap(), expected);
    }

    #[test]
    fn test_relative_from() {
        _test_relative_from(
            &PathBuf::from("/foo/bar"),
            &PathBuf::from("/foo/bar/baz"),
            PathBuf::from("baz"),
        );

        _test_relative_from(
            &PathBuf::from("/foo/bar"),
            &PathBuf::from("/foo/bar/baz/joe"),
            PathBuf::from("baz/joe"),
        );

        _test_relative_from(
            &PathBuf::from("/"),
            &PathBuf::from("/foo/bar/baz/joe"),
            PathBuf::from("foo/bar/baz/joe"),
        );

        _test_relative_from(
            &PathBuf::from("/baz"),
            &PathBuf::from("/foo/bar/baz/joe"),
            PathBuf::from("foo/bar/baz/joe"),
        );
    }
}
