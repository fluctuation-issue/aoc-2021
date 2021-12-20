#!/bin/sh

# usage: sh run_day.sh <day> [input file name]
# run cargo r with the correct binary and set the file path to puzzle/day_XX/<file path>

day=$(printf '%02d' "$1")
puzzle="puzzle/day_$day/"${2:-input.txt}
cargo r --bin "day_$day" -- "$puzzle"

