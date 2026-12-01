
#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "$0")"

days=${1:-12}

if [[ ! "$days" =~ ^([1-9]|1[0-2])$ ]]; then
    echo "Usage: $0 <number of days (1-12)>"
    exit 1
fi

table=$(mktemp)
trap 'rm -f "$table"' EXIT

printf '| Problem | Wall time |\n' > "$table"
printf '| :--- | ---: |\n' >> "$table"

for ((i = 1; i <= days; i++)); do
    day=$(printf 'day%02d' "$i")

    if [[ ! -f "$day/Cargo.toml" || ! -f "$day/data.txt" ]]; then
        echo "Skipping $day: missing Cargo.toml or data.txt"
        continue
    fi

    echo "Building $day..."

    cargo build \
        --release \
        --quiet \
        --manifest-path "$day/Cargo.toml" \
        --target-dir "$day/target"

    echo "Benchmarking $day..."

    elapsed=$(python3 - "$day" <<'PY'
import sys
import time
import subprocess
import statistics

day = sys.argv[1]
runs = 20
times = []

for _ in range(runs):
    start = time.perf_counter_ns()

    subprocess.run(
        [f"./target/release/{day}", "data.txt"],
        cwd=day,
        stdout=subprocess.DEVNULL,
        check=True
    )

    times.append(time.perf_counter_ns() - start)

print(f"{statistics.median(times) / 1_000_000:.3f}")
PY
    )

    printf '| [Day %s](%s) | %s ms |\n' \
        "${day#day}" "$day" "$elapsed" >> "$table"

    echo "$day: $elapsed ms"
done

cp "$table" README.md

echo "README.md updated."

