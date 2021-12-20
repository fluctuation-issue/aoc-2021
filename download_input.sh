#!/bin/sh

# usage: sh download_input.sh session_id day
current_dir=$(realpath $(dirname "$0"))
parent=$(dirname "$current_dir")

session_id="$1"
day="$2"

sh "$parent/download_input.sh" "$session_id" "$day" 2021
