<h1 align="center">rattle_blurhash</h1>

<p align="center"><em>A few characters, and the page has something to show while the picture loads.</em></p>

[Blurhash](https://blurha.sh) placeholders for [Rattle](https://github.com/anthropics/rattle) and Rust, with no dependencies: a port
of the crate [blurhash](https://github.com/whisperfish/blurhash-rs) 0.2.3 under the same names.

## Features

- **Three functions.** `encode` makes the hash, `decode` makes the pixels, and `decode_into` fills a buffer that you have.
- **The names you know.** They are those of the crate blurhash.
- **Checked against the original.** `oracle/` holds it against blurhash 0.2.3.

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

- 7 unit tests, which pass under rustc (`cargo test`) and under Rattle (`bazel test //tests:rattle_blurhash_test`).
- 3 tests in `oracle/` against blurhash 0.2.3, all passing: `cd oracle && cargo test --release -- --include-ignored`.
  Two compare 20,000 pictures and 100,000 arbitrary hashes. The third puts every 32-bit float through the
  function that replaces `powf` for sRGB, every one that is not negative through the one for square roots, the 19
  values that get squared through the one for squares, and every one from 0 up to 120 through the cosine.
- `bench/` prints the same 3 checksums when rustc and when Rattle compiled it. No speed is claimed here.

## Proof status

The Rattle build of this crate and of its tests is proved (`bazel build //:rattle_blurhash` checks it), with Rattle at commit
`3237c149`. For `.rs` files such a proof means memory safety, no undefined behaviour, and nothing more. There are no
contracts here, so nothing is proved about what the functions return, and the code can still panic, run forever or
give wrong answers. Builds by cargo are not covered.

## Limits

- Hashes equal those of the original on Linux with glibc, whose cosine is built in here. On other systems the original
  itself can differ in the last digit.
- blurhash's optional features, such as the one for the image crate, are left out.
- As in the original, a pixel buffer of the wrong length panics: in `decode_into` any wrong length if the
  hash is good, in `encode` one that is too short for the colours it reads. `encode` does not notice one that is too long.
- x86-64 Linux is the only platform that was tested.

## Credits

This is a port of blurhash-rs by Raincal and contributors, used under the MIT License. The cosine is that of Arm's
Optimized Routines, also used under the MIT License. Both notices are in `NOTICE`. What was added is under the MIT
License in `LICENSE`.
