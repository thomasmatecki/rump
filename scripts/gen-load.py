"""Writes a load for `rump-client` to stdout: INSERTs, then MATCHes.

Usage: gen-load.py INSERTS MATCHES

Shaped like `benches/workload/mod.rs`: 20 keys, a skewed value
distribution, some `NOT IN` terms. Seeded, so every run writes the same
commands. See rump.wiki/PROFILING.md.
"""

import random
import sys

r = random.Random(8)
K, V = 20, 100
n_ins, n_match = int(sys.argv[1]), int(sys.argv[2])


def v():
    return min(int(r.expovariate(0.08)), V - 1)


for i in range(n_ins):
    terms = []
    for k in r.sample(range(K), r.randint(1, 5)):
        vals = sorted({v() for _ in range(r.randint(1, 3))})
        op = "NOT IN" if r.random() < 0.15 else "IN"
        terms.append(f"k{k} {op} {{{', '.join(map(str, vals))}}}")
    print(f"INSERT {' AND '.join(terms)} MATCHING {{id={i}}}")
for _ in range(n_match):
    print("MATCH {" + " ".join(f"k{k}={v()}" for k in r.sample(range(K), 8)) + "}")
