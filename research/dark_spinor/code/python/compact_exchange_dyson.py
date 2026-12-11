# Run from research/dark_spinor in Terminal:
#   state=$(mktemp)
#   cargo run --offline --locked --release \
#     --manifest-path code/rust/mixed_pair_imbalance/Cargo.toml \
#     --bin compact_exchange_dyson -- --state > "$state"
#   python3 -B code/python/compact_exchange_dyson.py "$state"
# Compare stdout with results/compact_exchange_dyson_python.txt.
"""Independently replay rows of the periodic Dyson and RPA system."""
import csv
import math
from pathlib import Path
import sys


# Read the rows exported by the Rust finite-grid solver. Reconstruct the
# Nambu entries in the archived momentum and frequency order.
def lattice_state(path):
    with path.open(newline="") as reader:
        rows = list(csv.DictReader(reader))
    keys = ("g00", "g01", "g10", "g11")
    greens = [tuple(complex(float(row[f"{key}_re"]), float(row[f"{key}_im"]))
                    for key in keys) for row in rows]
    screened = [complex(float(r["d_re"]), float(r["d_im"])) for r in rows]
    bubbles = [complex(float(r["p_re"]), float(r["p_im"])) for r in rows]
    return greens, screened, bubbles


def trace_product(a, b):
    return a[0]*b[0] + a[1]*b[2] + a[2]*b[1] + a[3]*b[3]


def main(path):
    greens, screened, bubbles = lattice_state(path)
    dims = (4, 4, 4, 12)
    momenta = [(i, j, k, n) for i in range(4) for j in range(4)
               for k in range(4) for n in range(12)]
    lookup = {key: i for i, key in enumerate(momenta)}
    temp, weight = 0.045, 0.045 / 64

    def shift(i, j, sign):
        return lookup[tuple((a+sign*b) % n for a,b,n in zip(momenta[i], momenta[j], dims))]

    def band(p):
        return -sum(math.cos(math.pi*k/2) for k in momenta[p][:3])/3 - 0.12

    def wave(p):
        return sum(4*math.sin(math.pi*k/4)**2 for k in momenta[p][:3])

    def fermion_frequency(p):
        return (2*momenta[p][3]+1-12)*math.pi*temp

    xis = [band(p) for p in range(len(greens))]
    bare = [(1/(1j*fermion_frequency(p)-x),0,0,1/(1j*fermion_frequency(p)+x))
            for p,x in enumerate(xis)]

    # Convolve the two propagators with the stored shifted grid and reduce
    # the product to its trace. The lattice sum uses periodic grid
    # indexing.
    def bubble(g, q):
        return -weight*sum(trace_product(g[shift(p,q,1)],g[p])
                           for p in range(len(g)))

    # Re-evaluate the bare exchange from the discrete transfer rather than
    # reusing the archived screening output.
    def exact_bare(q):
        n = momenta[q][3]
        nu = 2*math.pi*temp*min(n,12-n)
        value = 0.0
        for p in range(0,len(greens),12):
            for sign in (1,-1):
                a,b = sign*xis[p],sign*xis[shift(p,q,1)]
                fa,fb = (1/(1+math.exp(e/temp)) for e in (a,b))
                delta = b-a
                if nu == 0 and abs(delta)<1e-12:
                    value += fa*(1-fa)/temp
                else:
                    value += (fa-fb)*delta/(delta*delta+nu*nu)
        return value/64

    sample = (0,1,37,193,513)
    bubble_error = max(abs(bubble(greens,q)-bubble(bare,q)+exact_bare(q)-bubbles[q])
                       for q in sample)
    screened_error = max(abs(1/((0.25+wave(q))/0.15+bubbles[q])-screened[q])
                         for q in sample)
    fock_error = 0.0
    for p in sample:
        a,b,c,d = greens[p]
        g_inv_off = -b/(a*d-b*c)
        sigma_off = -weight * sum((4.2/(1+wave(q))+screened[q])*greens[shift(p,q,-1)][1]
                                  for q in range(len(greens)))
        fock_error = max(fock_error, abs(g_inv_off+sigma_off))

    probe = 193
    # Direct Ward displacement X_p = G_{p+Q}-G_p.
    x = [tuple(a-b for a,b in zip(greens[shift(p,probe,1)],greens[p]))
         for p in range(len(greens))]
    ward = 0.0
    for q in sample:
        dp = -weight * sum(trace_product(x[shift(p,q,1)],greens[p]) +
                           trace_product(greens[shift(shift(p,q,1),probe,1)],x[p])
                           for p in range(len(greens)))
        ward = max(ward,abs(dp))
    if max(bubble_error,screened_error,fock_error,ward)>1e-8:
        raise ArithmeticError("Independent replay failed")
    print(f"DS-B58 independent_dyson={fock_error:.9e} polarization={bubble_error:.9e} screened={screened_error:.9e}")
    print(f"DS-B59 independent_pure_gauge_polarization={ward:.9e}")


if __name__ == "__main__":
    main(Path(sys.argv[1]))
