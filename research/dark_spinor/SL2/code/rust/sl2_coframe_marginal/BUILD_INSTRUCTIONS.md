# Replay the coupled-measure example, DS-G97w

From the project root run:

```sh
s=research/dark_spinor/SL2
export CARGO_TARGET_DIR=$(mktemp -d)
cargo run --manifest-path "$s/code/rust/sl2_coframe_marginal/Cargo.toml" --release --locked --offline
/Applications/Wolfram.app/Contents/MacOS/WolframKernel -noprompt -script "$s/code/wolfram/sl2_coframe_marginal.wl"
```

Rust uses only its standard library. Wolfram sums the complex weights as
exact expressions. The two output files in SL2/results are named
sl2_coframe_marginal_rust.txt and sl2_coframe_marginal_wolfram.txt.
The mixed expectation retains the signed link label. The coframe marginal
first sums over that link label.
