# Rattle Eats Rust

*Formal Verification from Rust and Lean to AnTT and the x86 Model* by [Alexy Khrabrov](https://chiefscientist.org/).

[Both editions](https://firstpair.org/books/rattle-eats-rust/) · [Read](https://firstpair.org/read/rattle-eats-rust/) · [Dudley](https://firstpair.org/read/rattle-eats-rust/dudley/) · [Interactive introduction](https://firstpair.org/learn/rattle-eats-rust/)

Start with the [comparison](book/01.md). Follow a café’s ticket counter through Rust, Lean, AnTT and a native Rattle contract. The Dudley Edition adds sixteen scenes and the [original FPILFP portrait](https://github.com/firstpair/fpilfp/blob/734f0db7/docs/Dudley.md). See [acknowledgments](book/09.md) for original sources and writing assistance from Codex Astra 6.3.

## Run the examples

Keep the upstream [Rattle checkout](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56) beside this repository under the name `rattle`. The Rattle build requires x86-64 Linux. The baseline Rust and Lean checks run independently.

```sh
scripts/check.sh
(cd examples/math && antt check --no-cache src)
(cd examples && bazel build //counter:counter //quota:quota //till:till)
(cd examples && bazel run //counter:counter)
(cd examples && bazel run //till:till)
```

For the first edition we ran the Rust tests and both standalone mathematical proofs. The Bazel targets are exercises without a recorded Rattle verdict. The Rust caller tests use a Rust stand-in for the library. Read [Chapter 6](book/06.md) before interpreting them.

The two source manuscripts share numbered chapters. `scripts/prepare.py` inserts the actual listings from `examples/` and, for the Dudley Edition, the conversations from `book/dudley.md`. Run `python3 scripts/prepare.py original` and `python3 scripts/prepare.py dudley` to read the assembled Markdown in `build/`. See [FIRSTPAIR.md](FIRSTPAIR.md) for the release process.
