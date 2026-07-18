use std::path::{Path, PathBuf};

use mdict_rs::{Header, MddFile, MdxFile};

fn corpus_root() -> PathBuf {
    PathBuf::from("/home/initsnow/Documents/Dictionaries")
}

#[test]
#[ignore = "uses the full local dictionary corpus for lookup regression"]
fn corpus_lookup_and_normalization_regression() {
    let root = corpus_root();
    if !root.exists() {
        return;
    }

    let mut files = walk(&root);
    files.sort();

    for file in files {
        match file.extension().and_then(|ext| ext.to_str()) {
            Some("mdx") | Some("MDX") => {
                let dict = MdxFile::open(&file)
                    .unwrap_or_else(|error| panic!("failed to open {}: {error}", file.display()));
                let samples = dict
                    .keys_with_ordinals()
                    .take(16)
                    .map(|entry| entry.unwrap())
                    .collect::<Vec<_>>();
                assert!(!samples.is_empty(), "no mdx samples in {}", file.display());
                for sample in samples {
                    let key = dict
                        .key_at(sample.ordinal)
                        .unwrap_or_else(|error| {
                            panic!(
                                "ordinal mdx lookup failed for {} in {}: {error}",
                                sample.ordinal.get(),
                                file.display()
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "ordinal mdx lookup returned none for {} in {}",
                                sample.ordinal.get(),
                                file.display()
                            )
                        });
                    assert_eq!(
                        key,
                        sample.key,
                        "ordinal mdx lookup mismatch in {}",
                        file.display()
                    );
                    let exact = dict.lookup(&key).unwrap_or_else(|error| {
                        panic!(
                            "exact mdx lookup failed for {} in {}: {error}",
                            key,
                            file.display()
                        )
                    });
                    assert!(
                        exact.is_some(),
                        "exact mdx lookup returned none for {} in {}",
                        key,
                        file.display()
                    );
                    assert_variants_mdx(&dict, dict.header(), &key, &file);
                }
            }
            Some("mdd") | Some("MDD") => {
                let dict = MddFile::open(&file)
                    .unwrap_or_else(|error| panic!("failed to open {}: {error}", file.display()));
                let samples = dict
                    .keys_with_ordinals()
                    .take(16)
                    .map(|entry| entry.unwrap())
                    .collect::<Vec<_>>();
                assert!(!samples.is_empty(), "no mdd samples in {}", file.display());
                for sample in samples {
                    let key = dict
                        .key_at(sample.ordinal)
                        .unwrap_or_else(|error| {
                            panic!(
                                "ordinal mdd lookup failed for {} in {}: {error}",
                                sample.ordinal.get(),
                                file.display()
                            )
                        })
                        .unwrap_or_else(|| {
                            panic!(
                                "ordinal mdd lookup returned none for {} in {}",
                                sample.ordinal.get(),
                                file.display()
                            )
                        });
                    assert_eq!(
                        key,
                        sample.key,
                        "ordinal mdd lookup mismatch in {}",
                        file.display()
                    );
                    let exact = dict.lookup(&key).unwrap_or_else(|error| {
                        panic!(
                            "exact mdd lookup failed for {} in {}: {error}",
                            key,
                            file.display()
                        )
                    });
                    assert!(
                        exact.is_some(),
                        "exact mdd lookup returned none for {} in {}",
                        key,
                        file.display()
                    );
                    assert_variants_mdd(&dict, dict.header(), &key, &file);
                }
            }
            _ => {}
        }
    }
}

fn assert_variants_mdx(dict: &MdxFile, header: &Header, key: &str, file: &Path) {
    if header.strip_key {
        let variant = format!(" \t{key}\t ");
        assert!(
            dict.lookup(&variant)
                .unwrap_or_else(|error| panic!(
                    "strip-key mdx lookup failed for {} in {}: {error}",
                    key,
                    file.display()
                ))
                .is_some(),
            "strip-key mdx lookup returned none for {} in {}",
            key,
            file.display()
        );
    }

    if !header.key_case_sensitive
        && key.is_ascii()
        && key.chars().any(|ch| ch.is_ascii_alphabetic())
    {
        let lower = key.to_ascii_lowercase();
        let upper = key.to_ascii_uppercase();
        if lower != key {
            assert!(
                dict.lookup(&lower)
                    .unwrap_or_else(|error| panic!(
                        "lowercase mdx lookup failed for {} in {}: {error}",
                        key,
                        file.display()
                    ))
                    .is_some(),
                "lowercase mdx lookup returned none for {} in {}",
                key,
                file.display()
            );
        }
        if upper != key {
            assert!(
                dict.lookup(&upper)
                    .unwrap_or_else(|error| panic!(
                        "uppercase mdx lookup failed for {} in {}: {error}",
                        key,
                        file.display()
                    ))
                    .is_some(),
                "uppercase mdx lookup returned none for {} in {}",
                key,
                file.display()
            );
        }
    }
}

fn assert_variants_mdd(dict: &MddFile, header: &Header, key: &str, file: &Path) {
    if header.strip_key {
        let variant = format!(" \t{key}\t ");
        assert!(
            dict.lookup(&variant)
                .unwrap_or_else(|error| panic!(
                    "strip-key mdd lookup failed for {} in {}: {error}",
                    key,
                    file.display()
                ))
                .is_some(),
            "strip-key mdd lookup returned none for {} in {}",
            key,
            file.display()
        );
    }

    if !header.key_case_sensitive
        && key.is_ascii()
        && key.chars().any(|ch| ch.is_ascii_alphabetic())
    {
        let lower = key.to_ascii_lowercase();
        let upper = key.to_ascii_uppercase();
        if lower != key {
            assert!(
                dict.lookup(&lower)
                    .unwrap_or_else(|error| panic!(
                        "lowercase mdd lookup failed for {} in {}: {error}",
                        key,
                        file.display()
                    ))
                    .is_some(),
                "lowercase mdd lookup returned none for {} in {}",
                key,
                file.display()
            );
        }
        if upper != key {
            assert!(
                dict.lookup(&upper)
                    .unwrap_or_else(|error| panic!(
                        "uppercase mdd lookup failed for {} in {}: {error}",
                        key,
                        file.display()
                    ))
                    .is_some(),
                "uppercase mdd lookup returned none for {} in {}",
                key,
                file.display()
            );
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
