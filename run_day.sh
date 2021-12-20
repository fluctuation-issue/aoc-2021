#!/bin/sh

# usage: sh ./run_day.sh [day] [input_file_path]

current_dir=$(realpath $(dirname "$0"))
parent=$(dirname "$current_dir")

day="$1"
input_file_path="$2"

sh "$parent/run_day.sh" "$day" "$input_file_path" 2021
