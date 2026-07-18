use std::path::{Path, PathBuf};

use mdict_rs::{MddFile, MdxFile};

fn corpus_root() -> PathBuf {
    PathBuf::from("/home/initsnow/Documents/Dictionaries")
}

#[test]
#[ignore = "uses the full local dictionary corpus"]
fn every_local_dictionary_opens_and_decodes_first_entry() {
    let root = corpus_root();
    if !root.exists() {
        return;
    }

    let mut files = walk(&root);
    files.sort();
    assert!(!files.is_empty(), "no mdx/mdd files found under {:?}", root);

    for file in files {
        match file.extension().and_then(|ext| ext.to_str()) {
            Some("mdx") | Some("MDX") => {
                let dict = MdxFile::open(&file)
                    .unwrap_or_else(|error| panic!("failed to open {}: {error}", file.display()));
                let first = dict
                    .entries()
                    .next()
                    .transpose()
                    .unwrap_or_else(|error| {
                        panic!(
                            "failed to decode first mdx entry in {}: {error}",
                            file.display()
                        )
                    })
                    .unwrap_or_else(|| panic!("no mdx entries in {}", file.display()));
                assert!(
                    !first.key.is_empty(),
                    "first mdx key is empty in {}",
                    file.display()
                );
                assert!(
                    !first.text.is_empty(),
                    "first mdx record is empty in {}",
                    file.display()
                );
            }
            Some("mdd") | Some("MDD") => {
                let dict = MddFile::open(&file)
                    .unwrap_or_else(|error| panic!("failed to open {}: {error}", file.display()));
                let first = dict
                    .entries()
                    .next()
                    .transpose()
                    .unwrap_or_else(|error| {
                        panic!(
                            "failed to decode first mdd entry in {}: {error}",
                            file.display()
                        )
                    })
                    .unwrap_or_else(|| panic!("no mdd entries in {}", file.display()));
                assert!(
                    !first.key.is_empty(),
                    "first mdd key is empty in {}",
                    file.display()
                );
                assert!(
                    !first.data.is_empty(),
                    "first mdd record is empty in {}",
                    file.display()
                );
            }
            _ => {}
        }
    }
}

fn walk(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if matches!(
                path.extension().and_then(|ext| ext.to_str()),
                Some("mdx" | "MDX" | "mdd" | "MDD")
            ) {
                out.push(path);
            }
        }
    }
    out
}
