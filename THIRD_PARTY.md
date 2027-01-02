# Rust and Clippy

Whippy uses the [Rust compiler and Clippy implementations](docs/implementation-references.md) as references for its checks. The Rust Project generally offers [MIT or Apache-2.0](https://github.com/rust-lang/rust/blob/0ef1bc386059596dada8fb65b50425aab2ea637a/COPYRIGHT). The following MIT notice also applies to adaptations of Rust Project code under that option.

The default identifier spellings for `doc_markdown` come from [Clippy’s configuration](https://github.com/rust-lang/rust/blob/0ef1bc386059596dada8fb65b50425aab2ea637a/src/tools/clippy/clippy_config/src/conf.rs#L20-L45). The MIT notice below covers that list.

The written struct field-name check adapts Clippy's [underscore-delimited affix checks](https://github.com/rust-lang/rust/blob/0ef1bc386059596dada8fb65b50425aab2ea637a/src/tools/clippy/clippy_lints/src/item_name_repetitions.rs#L293) and its [case conversion](https://github.com/rust-lang/rust/blob/0ef1bc386059596dada8fb65b50425aab2ea637a/src/tools/clippy/clippy_utils/src/str_utils.rs#L247) under the MIT notice below.

## Clippy UI cases

The files enumerated by `corpus/clippy/blobs.json` are unmodified Clippy UI tests, configurations and compiler output from [rust-lang/rust](https://github.com/rust-lang/rust/tree/0ef1bc386059596dada8fb65b50425aab2ea637a/src/tools/clippy/tests), licensed under the MIT option. Check content against the pinned Git blob identifiers with `python3 scripts/clippy-corpus.py`. The same notice covers the full [test inventory](docs/clippy-suite.md) and optional test data retrieved by `python3 scripts/clippy_suite.py --fetch`.

The notice also covers the [explicit IntoIterator loop UI fixture](https://github.com/rust-lang/rust/blob/0ef1bc386059596dada8fb65b50425aab2ea637a/src/tools/clippy/tests/ui/explicit_into_iter_loop.rs) used in the rule's development history. The current differential control uses original Rust cases.

MIT License

Copyright (c) The Rust Project Contributors

Permission is hereby granted, free of charge, to any
person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the
Software without restriction, including without
limitation the rights to use, copy, modify, merge,
publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software
is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice
shall be included in all copies or substantial portions
of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
DEALINGS IN THE SOFTWARE.

# Analysis libraries

Whippy links [rust-analyzer](https://github.com/rust-lang/rust-analyzer) libraries from crates.io under the same choice of MIT or Apache-2.0. Cargo.lock pins the packages. The syntax visitor vocabulary uses the SyntaxKind names from ra_ap_parser 0.0.373. The worker uses their HIR, project model and macro expansion interfaces.

# Independent replay inputs

The [itoa source file](corpus/holdout/NOTICE.txt) and [arrayvec source tree](corpus/holdout/arrayvec/NOTICE.txt) are copied from their published crate archives under MIT OR Apache-2.0. The linked notices record versions, paths, hashes and adjacent license texts. Run `python3 scripts/check-replay.py` to verify the inputs and compare integer division diagnostics.

## Unicode normalization

The literal checker uses `unicode-normalization` 0.1.26 (MIT OR Apache-2.0). The identifier checker uses `unicode-script` 0.5.8 (MIT OR Apache-2.0). Their Unicode data carries the [Unicode License v3](LICENSE-UNICODE).
