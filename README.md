# Rattle by Example: example code

The example code for the book *Rattle by Example*, [readable online](https://opendomain.github.io/rattle-by-example/). The companion code for *Proven Code* is in [rattle-book-code](https://github.com/opendomain/rattle-book-code).

## What is here

`examples/` holds the programs by chapter (`ch01` is Chapter 1). Each `.rs` file is one program or set of tests. Each folder with a `BUILD.bazel` is a small Rattle package.

## Running the Rust

With Rust 1.100 or later:

    rustc --edition 2024 examples/ch01/hello.rs -o /tmp/hello && /tmp/hello

Add `--test` for a file that holds tests. To compile every file, run the tests and compare what is printed with the book, with Rust 1.100.1:

    sh check.sh

The `rust` workflow does this on every push. `BOOK_COMMIT` records the version of the book the expected output was taken from.

## The Rattle code

The `rattle` workflow builds every package here with the compiler commit in `RATTLE_COMMIT` and an unofficial prebuilt copy of the compiler, whose hash is checked. Its latest run is the record of what builds. To try it yourself, clone [Rattle](https://github.com/anthropics/rattle) next to this repository as `../rattle`, check out the commit in `RATTLE_COMMIT`, build the compiler as its guide says, then build a package:

    bazel build //examples/ch02/prove

Rattle is a research preview, not maintained and not security audited. Do not rely on it for anything that matters.

## Try it with Rattle

[Run the book code with Rattle: a reader's guide](build-rattle-steps.md) walks through renting a Linux server, getting a compiler, testing the code from both books, and building Rattle yourself. The server costs money until you delete it, and the guide's Rattle steps have not been run yet.

## License

The example code is Copyright 2026 Ric Johnson and licensed under the [Apache License 2.0](LICENSE). This covers the code in this repository, not the text of the book.
