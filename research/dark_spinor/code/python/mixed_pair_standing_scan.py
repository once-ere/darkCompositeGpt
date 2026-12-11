# Compare bounded standing-wave trial states using the existing Cargo
# driver.
# From research/dark_spinor, run with Python 3:
#   cargo build --manifest-path code/rust/mixed_pair_imbalance/Cargo.toml \
#     --bin nonlinear_standing_wave --release --locked --offline
# Set bin to the resulting binary and run:
#   python3 -B code/python/mixed_pair_standing_scan.py "$bin" \
#     figures/mixed_pair_nonlinear_curve.csv
# Add --fine-csv figures/mixed_pair_standing_scan.csv for the refinement.
# Compare stdout with the archived scan CSV or results/mixed_pair_standing_scan_fine.txt.
"""Compare bounded standing-wave candidates at five fixed mismatches."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import csv
from pathlib import Path
from subprocess import run

MISMATCHES = ("0.70000000", "0.70975000", "0.73000000", "0.74950000", "0.75700000")


def record(executable, cutoff, b, d, u, orders):
    """Use the existing Cargo binary, with a firm bound on each subprocess."""
    if d == 0:
        return 0.0
    args = [executable, cutoff, b, f"{u:.8f}", f"{d:.8f}", *orders]
    line = run(args, check=True, capture_output=True, text=True, timeout=90).stdout.splitlines()[-1]
    if not line.startswith("DS-B35 "):
        raise ValueError(f"Unexpected standing-wave report: {line}")
    return float(dict(pair.split("=") for pair in line.split()[1:])["total"])


def search(pool, binary, b):
    cutoff, orders = "12", ("16", "10", "8")

    def evaluate(bounds):
        candidates = sorted(set((round(d, 8), round(u, 8)) for d, u in bounds))
        energies = pool.map(lambda point: record(binary, cutoff, b, *point, orders), candidates)
        return min(zip(energies, candidates))

    # First search a fixed rectangular candidate grid. Refine the candidate
    # locally before changing the physical integration cutoff.
    coarse = [(d, u) for d in (0.04, 0.10, 0.16, 0.22, 0.28, 0.34, 0.40, 0.46, 0.52, 0.58)
              for u in (0.60, 0.70, 0.80, 0.90, 1.00, 1.10)]
    _, (d_hint, u_hint) = evaluate(coarse)
    fine = [(d_hint + dd, u_hint + du) for dd in (-0.03, -0.015, 0, 0.015, 0.03)
            for du in (-0.04, -0.02, 0, 0.02, 0.04)]
    return evaluate(fine)


def fine_check(binary, scan):
    """Verify three candidates against their lowest competing trial."""
    with scan.open(newline="") as stream:
        rows = {row["b"]: row for row in csv.DictReader(stream)}

    # Increase the integration orders at the same selected trial and compare
    # the refined energy with the lowest of three competitors.
    def check(b):
        row = rows[b]
        d, u = float(row["gap_per_harmonic"]), float(row["doppler"])
        fine = record(binary, "174.65077716590787", b, d, u, ("42", "22", "14"))
        difference = fine - float(row["physical_trial"])
        threshold = min(float(row[key]) for key in ("uniform", "plane_wave", "normal"))
        assert fine < threshold
        assert abs(difference) < 0.3 * (threshold - fine)
        check_id = "DS-B39" if b == "0.74950000" else "DS-B38"
        return (f"{check_id} b={b} fine_energy={fine:.12f} "
                f"refined_minus_coarse={difference:.12f} lowest_reference={threshold:.12f}")

    with ThreadPoolExecutor(max_workers=3) as pool:
        for report in pool.map(check, ("0.70000000", "0.73000000", "0.74950000")):
            print(report, flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("plane_wave_csv", type=Path)
    parser.add_argument("--fine-csv", type=Path, help="check selected rows from a completed scan")
    args = parser.parse_args()
    if args.fine_csv is not None:
        fine_check(args.binary, args.fine_csv)
        return
    with args.plane_wave_csv.open(newline="") as stream:
        wave = {row["b"]: row for row in csv.DictReader(stream)}

    with ThreadPoolExecutor(max_workers=4) as pool:
        selected = []
        for b in MISMATCHES:
            reduced, (d, u) = search(pool, args.binary, b)
            selected.append((b, d, u, reduced))
        print("b,gap_per_harmonic,doppler,reduced_trial,physical_trial,uniform,plane_wave,normal", flush=True)

        # Report a separate trial using the physical cutoff. The reduced-
        # cutoff scan serves only to locate candidates.
        def check(item):
            b, d, u, diagnostic = item
            physical = record(args.binary, "174.65077716590787", b, d, u, ("28", "16", "12"))
            trial = wave[b]
            return (b, f"{d:.8f}", f"{u:.8f}", f"{diagnostic:.12f}", f"{physical:.12f}",
                    trial["uniform"], trial["plane_wave"], trial["normal"])

        for line in pool.map(check, selected):
            print(",".join(line), flush=True)


if __name__ == "__main__":
    main()
