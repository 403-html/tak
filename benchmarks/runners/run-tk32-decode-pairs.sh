#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C

if [[ $# -ne 4 ]]; then
    echo "usage: $0 CONTROL CANDIDATE INPUT ARTIFACT" >&2
    exit 64
fi

control=$(realpath -- "$1")
candidate=$(realpath -- "$2")
input=$(realpath -- "$3")
artifact=$(realpath -- "$4")
if [[ ! -x "$control" || ! -x "$candidate" ]]; then
    echo "error: both decoder paths must be executable" >&2
    exit 66
fi

runner=$(dirname -- "$0")/measure.py
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT

digest() {
    sha256sum <"$1" | cut -d' ' -f1
}

input_bytes=$(stat -c%s -- "$input")
input_hash=$(digest "$input")
artifact_bytes=$(stat -c%s -- "$artifact")
artifact_hash=$(digest "$artifact")
control_hash=$(digest "$control")
candidate_hash=$(digest "$candidate")

run() {
    local arm=$1 decoder=$2 hash=$3 repetition=$4 time rss user_cpu system_cpu
    python3 "$runner" --timing "$stage/timing" --stdout /dev/null --cpu-time bash -o pipefail -c '
        "$1" decode-variable-order "$2" - --max-output "$3" | cmp -- "$4" -
    ' tak "$decoder" "$artifact" "$input_bytes" "$input"
    IFS=$'\t' read -r time rss user_cpu system_cpu <"$stage/timing"
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\ttrue\t%s\t%s\n' \
        "$input_hash" "$input_bytes" "$artifact_hash" "$artifact_bytes" \
        "$arm" "$hash" "$repetition" "$time" "$rss" "$user_cpu" "$system_cpu"
}

printf 'input_sha256\tinput_bytes\tartifact_sha256\tartifact_bytes\tdecoder\tdecoder_sha256\trepetition\tdecode_compare_seconds\tdecode_compare_rss_kib\texact\tdecode_compare_user_cpu_seconds\tdecode_compare_system_cpu_seconds\n'
for repetition in 0 1 2 3 4 5; do
    if (( repetition % 2 == 0 )); then
        run candidate "$candidate" "$candidate_hash" "$repetition"
        run control "$control" "$control_hash" "$repetition"
    else
        run control "$control" "$control_hash" "$repetition"
        run candidate "$candidate" "$candidate_hash" "$repetition"
    fi
done
