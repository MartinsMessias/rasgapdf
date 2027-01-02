#!/usr/bin/env python3
"""Benchmark RasgaPDF against pypdf, pdfminer.six and pypdfium2 (issue #18).

Measures, per parser and PDF: median wall-clock latency over N runs and
peak Python-side memory (tracemalloc) during extraction, then prints a
Markdown summary table.

Every competitor is optional: parsers that are not installed are
reported as skipped instead of crashing the run.

Usage:
    pip install rasgapdf pypdf pdfminer.six pypdfium2
    python tests/benchmarks/compare_parsers.py [PDF ...] [--runs 5]

With no PDF argument it benchmarks the fixtures in tests/fixtures/.
"""

from __future__ import annotations

import argparse
import statistics
import sys
import time
import tracemalloc
from pathlib import Path
from typing import Callable, Dict, List, Optional

REPO_ROOT = Path(__file__).resolve().parents[2]
# Allow running from a source checkout without installing the package.
sys.path.insert(0, str(REPO_ROOT / "bindings" / "python"))


def extract_rasgapdf(path: Path) -> int:
    import rasgapdf

    doc = rasgapdf.parse_pdf(str(path))
    chars = 0
    for page in doc.get("pages", []):
        for block in page.get("text_blocks", []):
            for line in block.get("lines", []):
                chars += len(line.get("text", ""))
    return chars


def extract_pypdf(path: Path) -> int:
    from pypdf import PdfReader

    reader = PdfReader(str(path))
    return sum(len(page.extract_text() or "") for page in reader.pages)


def extract_pdfminer(path: Path) -> int:
    from pdfminer.high_level import extract_text

    return len(extract_text(str(path)))


def extract_pypdfium2(path: Path) -> int:
    import pypdfium2 as pdfium

    pdf = pdfium.PdfDocument(str(path))
    chars = 0
    for page in pdf:
        textpage = page.get_textpage()
        chars += len(textpage.get_text_range())
        textpage.close()
        page.close()
    pdf.close()
    return chars


PARSERS: Dict[str, Callable[[Path], int]] = {
    "RasgaPDF": extract_rasgapdf,
    "pypdf": extract_pypdf,
    "pdfminer.six": extract_pdfminer,
    "pypdfium2": extract_pypdfium2,
}


def bench_one(fn: Callable[[Path], int], path: Path, runs: int) -> Optional[Dict[str, float]]:
    """Median latency (ms), peak traced memory (KiB) and extracted chars.

    Returns None when the parser is not installed; other errors
    propagate so a broken parser cannot hide behind a skip.
    """
    times_ms: List[float] = []
    peak_kib = 0.0
    chars = 0
    for _ in range(runs):
        tracemalloc.start()
        start = time.perf_counter()
        try:
            chars = fn(path)
        except ImportError:
            tracemalloc.stop()
            return None
        times_ms.append((time.perf_counter() - start) * 1000.0)
        _, peak = tracemalloc.get_traced_memory()
        tracemalloc.stop()
        peak_kib = max(peak_kib, peak / 1024.0)
    return {
        "median_ms": statistics.median(times_ms),
        "min_ms": min(times_ms),
        "peak_kib": peak_kib,
        "chars": float(chars),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pdfs", nargs="*", help="PDF files (default: tests/fixtures/*.pdf)")
    parser.add_argument("--runs", type=int, default=5, help="Runs per parser (default: 5)")
    parser.add_argument("--output", help="Also write the Markdown table to this file")
    args = parser.parse_args()

    pdfs = [Path(p) for p in args.pdfs] or sorted(
        (REPO_ROOT / "tests" / "fixtures").glob("*.pdf")
    )
    if not pdfs:
        print("No PDF files to benchmark.", file=sys.stderr)
        return 1

    lines = [
        "| PDF | Parser | Median (ms) | Min (ms) | Peak mem (KiB) | Chars |",
        "| --- | --- | ---: | ---: | ---: | ---: |",
    ]
    for pdf in pdfs:
        for name, fn in PARSERS.items():
            result = bench_one(fn, pdf, args.runs)
            if result is None:
                lines.append(f"| {pdf.name} | {name} | skipped (not installed) | | | |")
            else:
                lines.append(
                    f"| {pdf.name} | {name} | {result['median_ms']:.2f} "
                    f"| {result['min_ms']:.2f} | {result['peak_kib']:.0f} "
                    f"| {int(result['chars'])} |"
                )
    table = "\n".join(lines)
    print(table)
    if args.output:
        Path(args.output).write_text(table + "\n", encoding="utf-8")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
