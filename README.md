# Advent of code

These are the solutions to [Advent of code](https://adventofcode.com).

## Running

To run the solution for a given day, add your input file as `./inputs/YYYY/dayDD.txt`, e.g. `inputs/2026/day01.txt`.

Then run
```bash
YEAR=2026
day=01
cargo run --release -p y$YEAR --bin day$DAY
```

which will output the answer and some metadata. For example:

```
== input ==
part 1: 64195560 (2.883125ms)
part 2: 294123312 (2.521167ms)
```

The `--release` flag is optional, and can be omitted for problems that do not require heavy computation, for instance during development.

## Examples

Example files can be added as `./inputs/YYYY/dayDD.example*.txt`, with 0 or more characters (e.g. `./inputs/2026/day01.example.txt` and `./inputs/2026/day01.example13.txt`).

They will be run in alphabetical order and before the input. Consequently, the output has a first part that may look like

```
== day01.example.txt ==
part 1: 186276 (299µs)
part 2: 193050 (48.75µs)
```