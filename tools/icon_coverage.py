#!/usr/bin/env python3
"""Track per-device custom Metro icon.svg coverage across all OmniPatch hardware profiles."""
from collections import Counter
from pathlib import Path

DEVICES_DIR = Path(__file__).resolve().parent.parent / "devices"


def main() -> None:
    total = 0
    covered = 0
    by_mfg_total = Counter()
    by_mfg_covered = Counter()

    for mfg_dir in sorted(p for p in DEVICES_DIR.iterdir() if p.is_dir()):
        for model_dir in sorted(p for p in mfg_dir.iterdir() if p.is_dir()):
            if not (model_dir / "profile.yaml").is_file():
                continue
            total += 1
            by_mfg_total[mfg_dir.name] += 1
            if (model_dir / "icon.svg").is_file():
                covered += 1
                by_mfg_covered[mfg_dir.name] += 1

    pct = (covered / total * 100.0) if total else 0.0
    print(f"OmniPatch Per-Device Custom Icon Coverage: {covered} / {total} ({pct:.1f}%)")
    print("-" * 58)
    print(f"{'Manufacturer':24s} {'Custom':>8s} {'Total':>8s} {'Pct':>8s}")
    print("-" * 58)
    for mfg, cnt in by_mfg_total.most_common(25):
        c = by_mfg_covered[mfg]
        p = (c / cnt * 100.0) if cnt else 0.0
        marker = " *" if c > 0 else ""
        print(f"{mfg:24s} {c:8d} {cnt:8d} {p:7.1f}%{marker}")


if __name__ == "__main__":
    main()
