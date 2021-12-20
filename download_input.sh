[[ -n "$1" && -n "$2" ]] || { 1>&2 echo 'Usage: sh download_input.sh session_id day [year]'; exit 1; }
session_id="$1"
day="$2"
padded_day=$(printf '%02d' "$2")
year=${3:-2021}

output_dir="puzzle/day_$padded_day"
output="$output_dir/input.txt"
[[ -d "$output_dir" ]] || mkdir "$output_dir"
[[ -e "$output" ]] && { 1>&2 echo "$output already exists"; exit 1; } || curl -b session="$session_id" "https://adventofcode.com/$year/day/$day/input" -o "$output"
