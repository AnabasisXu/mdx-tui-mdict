# Changelog

All notable changes to this project will be documented in this file.

## 0.1.0

Initial public release candidate.

Highlights:

- library-first MDX / MDD parser for the v2.0 layout
- lazy key-block and record-block decoding
- `lookup()` and `entries()` APIs for both MDX and MDD
- keyword-index decryption support
- passcode-aware keyword-header support in the API
- optional `lzo` feature for LZO-compressed blocks
- local corpus regression tests and fuzz harness scaffolding

## 0.1.1

Additive API release for lower-memory MDD resource delivery.

Highlights:

- add `MddResourceSpan` for resolved-but-not-materialized MDD resource ranges
- add `MddFile::lookup_span()` to separate key lookup from payload materialization
- add `MddFile::read_record_span_with()` for chunked record-span reads
- expose the chunked read path in the core so downstream HTTP services can stream large binary resources without building a full `Vec<u8>` first

## 0.1.2

Additive iteration API release for key-only scans.

Highlights:

- add `MdxFile::keys()` and `MddFile::keys()` for lazy key iteration without record reads
- add `MdxKeyIter` and `MddKeyIter` to the public API
- keep `entries()` as the full key-plus-record iteration path
- extend `examples/bench_local.rs` to report key-only and full-entry scan timings

## 0.1.3

Additive indexing API release for stable key ordinals.

Highlights:

- add shared `KeyOrdinal` for zero-based key ordinals within a dictionary snapshot
- add `keys_with_ordinals()` and `key_at()` to both `MdxFile` and `MddFile`
- add `MdxOrdinalKey` / `MddOrdinalKey` and their iterator types to the public API
- validate that keyword block entry counts sum to the declared total during open

## 0.1.4

Additive batch key-resolution API release for ordinal lookups.

Highlights:

- add `keys_at()` to both `MdxFile` and `MddFile` for batch ordinal-to-key resolution
- resolve batched ordinals in input order while decoding each touched key block once
- keep out-of-range ordinals as `None` instead of failing the whole batch
