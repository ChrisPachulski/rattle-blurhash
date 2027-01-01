<h1 align="center">rattle_blurhash</h1>

<p align="center"><em>A few characters, and the page has something to show while the picture loads.</em></p>

[Blurhash](https://blurha.sh) placeholders for [Rattle](https://github.com/anthropics/rattle) and Rust, with no dependencies: a port
of the crate [blurhash](https://github.com/whisperfish/blurhash-rs) 0.2.3 under the same names.

## Features

- **Three functions.** `encode` makes the hash, `decode` makes the pixels, and `decode_into` fills a buffer that you have.
- **The names you know.** They are those of the crate blurhash.
- **The same hashes, faster.** 2.8 to 5.2 times as fast as blurhash 0.2.3 at encoding and 2.0 to 2.7 times at decoding, with every
  result the same: see [bench/RESULTS.md](bench/RESULTS.md), which also names where a rival is faster.
- **Proved.** No input makes `decode` panic or run forever, and a hash has the length that the format gives it.

## Usage

With Bazel, in your `MODULE.bazel`:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "/path/to/rattle/rattle")

bazel_dep(name = "rattle_blurhash")
git_override(
    module_name = "rattle_blurhash",
    remote = "https://github.com/ChrisPachulski/rattle-blurhash.git",
    branch = "main",  # or pin it: commit = "..."
)
```

and `"@rattle_blurhash//:rattle_blurhash"` in the `deps` of your crate. `rattle` is the `rattle/` folder of a checkout of
[Rattle](https://github.com/anthropics/rattle) whose compiler is built; change its path in this repository's
`MODULE.bazel` too if you build here.

With cargo (Rust 2024 edition; tested with 1.96): `rattle_blurhash = { git = "https://github.com/ChrisPachulski/rattle-blurhash" }`.

```rust
// 4 by 3 components, from RGBA pixels.
let hash = rattle_blurhash::encode(4, 3, width, height, &rgba)?;
let pixels = rattle_blurhash::decode(&hash, 32, 32, 1.0)?;
```

## How it works

```mermaid
%%{init: {"flowchart": {"defaultRenderer": "elk"}} }%%
flowchart TD
    rgba[/"RGBA pixels"/] --> encode["encode: 1 to 9 components each way"]
    encode --> hash[("hash, in base 83")]
    hash --> decode["decode: the width and height you ask for"]
    decode --> blur[\"RGBA pixels, blurred"/]
```

## What was tested

- 5 unit tests, which pass under rustc (`cargo test`) and under Rattle (`bazel test //tests:rattle_blurhash_test`).
- 3 tests in `oracle/` against blurhash 0.2.3, all passing: `cd oracle && cargo test --release -- --include-ignored`.
  Two compare 20,000 pictures and 100,000 arbitrary hashes. The third puts every 32-bit float through the
  function that replaces `powf` for sRGB, every one that is not negative through the one for square roots, the 19
  values that get squared through the one for squares, and every one from 0 up to 120 through the cosine.
- `bench/` prints the same 8 checksums when rustc and when Rattle compiled it.

## Proof status

`bazel build //:rattle_blurhash` proves this crate, with no axiom and nothing marked `unproved`. All functions of the
format and the sums are `#[total]`: they never panic and always end. Their contracts are in `src/*.rt`, the words they use in
`specs/`. The main ones:

- `base83::encode_into` adds the number's last digits, as many as asked for, and `decoded (encoded length value)` is
  `Ok (value % 83 ^ length)`.
- `base83::decode` gives a number only for digits, and then `encoded (length text) value` is that text again. So each undoes the other.
- `encode` gives a text that is a hash with these components, and `length text ≡ 4 + 2 * (across * down)`. It gives an error only for
  components outside 1 to 9 or for a buffer that is too short.
- `decode` and `decode_into` succeed only for a well-formed hash, and then there are `4 * (width * height)` bytes. They refuse only a text
  that is no hash, a buffer of the wrong length, or a picture of `2 ^ 63` bytes or more.

Not proved: the unit tests; that the colours are right, which the oracle tests instead; the text of the errors; and builds by cargo, which compile
`cargo/`, the same code without its contracts. `perl twins.pl` writes that folder from `src/`, except `cargo/lanes.rs`, which is
written by hand.

## Limits

- Hashes equal those of the original on Linux with glibc, whose cosine is built in here. On other systems the original
  itself can differ in the last digit.
- blurhash's optional features, such as the one for the image crate, are left out.
- Where the original panics, this gives an error: `Error::BufferLength` for a pixel buffer of the wrong length in `decode_into` or one
  that is too short in `encode`, and `Error::ImageTooLarge`. A `match` over all errors needs these two. `encode` does not notice a
  buffer that is too long.
- A picture that does not fit in memory ends the program, as in any Rust code.
- x86-64 Linux is the only platform that was tested.

## Credits

This is a port of blurhash-rs by Raincal and contributors, used under the MIT License. The cosine is that of Arm's
Optimized Routines, also used under the MIT License. Both notices are in `NOTICE`. What was added is under the MIT
License in `LICENSE`.
