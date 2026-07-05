#!/usr/bin/env python3
"""Plot a zombie distribution graph from CSV data.

Expected CSV columns:
- zombies, probability
or
- zombies, count

If "count" is provided, probabilities are computed automatically.
"""

from __future__ import annotations

import argparse
import csv
from pathlib import Path
from typing import List, Tuple


def read_distribution(csv_path: Path) -> Tuple[List[int], List[float]]:
    with csv_path.open("r", newline="", encoding="utf-8") as f:
        reader = csv.DictReader(f)
        if not reader.fieldnames:
            raise ValueError("CSV file has no header row.")

        fieldnames = {name.strip().lower() for name in reader.fieldnames if name}
        has_probability = "probability" in fieldnames
        has_count = "count" in fieldnames

        if "zombies" not in fieldnames:
            raise ValueError("CSV must include a 'zombies' column.")
        if not has_probability and not has_count:
            raise ValueError("CSV must include either 'probability' or 'count' column.")

        zombies: List[int] = []
        raw_values: List[float] = []

        for row in reader:
            zombies.append(int(row["zombies"]))
            if has_probability:
                raw_values.append(float(row["probability"]))
            else:
                raw_values.append(float(row["count"]))

    if not zombies:
        raise ValueError("CSV contains no data rows.")

    if has_probability:
        probabilities = raw_values
    else:
        total = sum(raw_values)
        if total <= 0:
            raise ValueError("Count total must be > 0.")
        probabilities = [value / total * 100.0 for value in raw_values]

    pairs = sorted(zip(zombies, probabilities), key=lambda p: p[0])
    sorted_zombies, sorted_probabilities = zip(*pairs)
    return list(sorted_zombies), list(sorted_probabilities)


def plot_distribution(
    zombies: List[int], probabilities: List[float], output: Path, title: str
) -> None:
    # Import lazily so --help works even if matplotlib is not installed.
    import matplotlib.pyplot as plt

    plt.figure(figsize=(10, 5))
    plt.plot(zombies, probabilities, marker="o", linewidth=1.8)
    plt.fill_between(zombies, probabilities, alpha=0.15)
    plt.title(title)
    plt.xlabel("Zombie count")
    plt.ylabel("Probability (%)")
    plt.grid(True, linestyle="--", alpha=0.4)
    plt.tight_layout()
    plt.savefig(output, dpi=160)
    plt.close()


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        description="Draw a graph from zombie distribution CSV data."
    )
    parser.add_argument(
        "input",
        type=Path,
        help="Input CSV file with zombies + probability/count columns.",
    )
    parser.add_argument(
        "-o",
        "--output",
        type=Path,
        default=Path("zombie_distribution.png"),
        help="Output image path (default: zombie_distribution.png).",
    )
    parser.add_argument(
        "--title",
        default="Zombie Distribution Probability",
        help="Chart title.",
    )
    return parser


def main() -> None:
    parser = build_parser()
    args = parser.parse_args()

    zombies, probabilities = read_distribution(args.input)
    plot_distribution(zombies, probabilities, args.output, args.title)

    print(f"Graph saved to: {args.output}")


if __name__ == "__main__":
    main()

