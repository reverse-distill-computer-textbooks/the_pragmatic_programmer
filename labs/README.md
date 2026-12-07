# A contract with more than one property

Run `sh labs/check.sh` with Python 3, Rust 1.58 or newer, and a POSIX shell.
A run is a maximal consecutive group of equal bytes, represented by one
byte and its positive count. The pair of implementations checks all
3,280 strings of lengths zero to seven over a three-byte alphabet.

Round-tripping is necessary, but insufficient: treating every byte as a
run of length one still decodes to the input. Require positive counts and
different adjacent run values as well. Separate oracles group consecutive
values or locate the cuts where the value changes. An explicit mutant
drops the final run; the single-byte input is a minimal witness.

This bounded exercise is not a proof about all strings, a file format,
or a decoder for untrusted serialized data.
