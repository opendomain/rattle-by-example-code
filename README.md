# Rattle by Example: example code

The example code for the book *Rattle by Example*, [readable online](https://opendomain.github.io/rattle-by-example/). The companion code for *Proven Code* is in [rattle-book-code](https://github.com/opendomain/rattle-book-code).

## What is here

`examples/` holds the programs by chapter (`ch01` is Chapter 1). Each `.rs` file is one program or set of tests. Each folder with a `BUILD.bazel` is a small Rattle package.

## Running the Rust

With Rust 1.100 or later:

    rustc --edition 2024 examples/ch01/hello.rs -o /tmp/hello && /tmp/hello

Add `--test` for a file that holds tests. To compile every file and run the tests:

    sh check.sh

## The Rattle code

**None of the Rattle code here has been compiled or verified.** Expect errors. To try it, clone [Rattle](https://github.com/anthropics/rattle) next to this repository as `../rattle`, check out the commit in `RATTLE_COMMIT`, build the compiler as its guide says, then build a package:

    bazel build //examples/ch02/prove

Rattle is a research preview, not maintained and not security audited. Do not rely on it for anything that matters.

## Try it with Rattle

[Run the book code with Rattle: a reader's guide](build-rattle-steps.md) walks through renting a Linux server, getting a compiler, testing the code from both books, and building Rattle yourself. The server costs money until you delete it, and the guide's Rattle steps have not been run yet.

## License

The example code is Copyright 2026 Ric Johnson and licensed under the [Apache License 2.0](LICENSE). This covers the code in this repository, not the text of the book.
