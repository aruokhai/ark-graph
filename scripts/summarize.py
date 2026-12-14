#!/usr/bin/env python3
"""Print the README's markdown result tables from results/*.csv (stdlib only).

    python3 scripts/summarize.py [results_dir]
"""
import csv
import statistics as st
import sys
from collections import defaultdict

D = sys.argv[1] if len(sys.argv) > 1 else "results"


def rows(name):
    with open(f"{D}/{name}") as f:
        return list(csv.DictReader(f))


def t(ns):
    """Human-readable duration from nanoseconds."""
    ns = float(ns)
    for unit, div in (("s", 1e9), ("ms", 1e6), ("µs", 1e3)):
        if ns >= div:
            return f"{ns / div:.3g} {unit}"
    return f"{ns:.3g} ns"


def b(n):
    n = float(n)
    for unit, div in (("GB", 1e9), ("MB", 1e6), ("KB", 1e3)):
        if n >= div:
            return f"{n / div:.3g} {unit}"
    return f"{n:.0f} B"


def ratio(grb, bfs):
    return f"{grb / bfs:.2g}×" if bfs else "–"


def table(header, body):
    print("| " + " | ".join(header) + " |")
    print("|" + "---|" * len(header))
    for r in body:
        print("| " + " | ".join(str(c) for c in r) + " |")
    print()


def build_tables():
    B = rows("build.csv")
    key = {(r["engine"], r["threads"], r["topology"], r["n"]): r for r in B}
    topos = list(dict.fromkeys(r["topology"] for r in B))
    sizes = sorted({int(r["n"]) for r in B})
    print("### Construction, insertion and memory (median of 5, 1 thread)\n")
    body = []
    for topo in topos:
        for n in sizes:
            bf, gr = key.get(("bfs", "1", topo, str(n))), key.get(("grb", "1", topo, str(n)))
            if not (bf and gr):
                continue
            sb, sg = int(bf["build_ns"]) - int(bf["index_ns"]), int(gr["build_ns"]) - int(gr["index_ns"])
            noise = lambda d: t(d) if d > 0 else "≈0 (noise)"
            body.append([
                topo, f"{n:,}", f"{int(bf['vtxos']):,}", f"{int(bf['rounds']):,}", f"{int(bf['edges']):,}",
                t(bf["index_ns"]), noise(sb), noise(sg),
                t(bf["insert_ns_per_tx"]), t(gr["insert_ns_per_tx"]), t(gr["settle_ns"]),
                t(bf["interleaved_ns_per_tx"]), t(gr["interleaved_ns_per_tx"]),
                b(bf["store_bytes"]), b(gr["store_bytes"]), b(bf["index_bytes"]),
            ])
    table(["topology", "txs", "vtxos", "rounds", "edges", "shared index", "bfs store", "grb store", "bfs insert/tx",
           "grb insert/tx", "grb settle", "bfs origin check+insert", "grb origin check+insert", "bfs store bytes",
           "grb store bytes", "index bytes"], body)
    print("`store` = build time minus the shared VTXO index (txid hashing, mapping, validation), which both engines pay.\n"
          "`settle` = assembling GraphBLAS pending tuples after inserting `insert_m` transactions.\n")


def criterion_tables():
    C = rows("criterion.csv")
    per = defaultdict(list)
    for r in C:
        per[(r["group"], r["function"], r["value"])].append(float(r["sample_measured_value"]) / float(r["iteration_count"]))
    med = {k: st.median(v) for k, v in per.items()}
    groups = list(dict.fromkeys(r["group"] for r in C))
    ops = list(dict.fromkeys(r["function"].split("/")[0] for r in C))
    threads = sorted({r["value"] for r in C if r["function"].endswith("/grb")}, key=lambda s: int(s[1:]))
    print("### Query latency (Criterion, median per-iteration time)\n")
    for op in ops:
        body = []
        for g in groups:
            bf = med.get((g, f"{op}/bfs", "t1"))
            if bf is None:
                continue
            cells = [g.split("/")[0], f"{int(g.split('/')[1]):,}", t(bf)]
            for th in threads:
                gr = med.get((g, f"{op}/grb", th))
                cells += [t(gr), ratio(gr, bf)] if gr else ["–", "–"]
            body.append(cells)
        hdr = ["topology", "n", "bfs"]
        for th in threads:
            hdr += [f"grb {th}", f"grb/bfs {th}"]
        print(f"**{op}**\n")
        table(hdr, body)


def sweep_tables():
    Q = rows("queries.csv")
    threads = sorted({r["threads"] for r in Q if r["engine"] == "grb"}, key=int)
    by = defaultdict(list)
    for r in Q:
        by[(r["sweep"], r["param"], r["op"], r["engine"], r["threads"])].append(int(r["median_ns"]))
    n = Q[0]["n"]
    print(f"### Parameter sweep (n={int(n):,}; median over sampled targets)\n")
    keys = list(dict.fromkeys((r["sweep"], r["param"], r["op"]) for r in Q))
    body = []
    for s, p, o in keys:
        bf = st.median(by[(s, p, o, "bfs", "1")])
        cells = [s, p, o, t(bf)]
        for th in threads:
            gr = st.median(by[(s, p, o, "grb", th)])
            cells += [t(gr), ratio(gr, bf)]
        body.append(cells)
    hdr = ["sweep", "param", "op", "bfs"]
    for th in threads:
        hdr += [f"grb t{th}", f"grb/bfs t{th}"]
    table(hdr, body)

    # The sweep writes each query as one bfs row followed by one grb row per thread count.
    k = 1 + len(threads)
    queries = [{(r["engine"], r["threads"]): r for r in Q[i:i + k]} for i in range(0, len(Q), k)]
    shape = defaultdict(lambda: defaultdict(list))
    per_level = defaultdict(list)
    for q in queries:
        bf, gr = q.get(("bfs", "1")), q.get(("grb", "1"))
        if not (bf and gr) or int(gr["levels"]) == 0:
            continue
        w = int(gr["max_frontier"])
        bucket = "1" if w <= 1 else "2–10" if w <= 10 else "11–100" if w <= 100 else "101–1k" if w <= 1000 else ">1k"
        for th in threads:
            g = q.get(("grb", th))
            if g:
                shape[bucket][th].append(int(g["median_ns"]) / int(bf["median_ns"]))
        if gr["op"] in ("ancestors", "descendants", "union", "origin"):
            per_level[gr["sweep"]].append((int(gr["median_ns"]) / (int(gr["levels"]) + 1), int(bf["median_ns"]) / (int(bf["levels"]) + 1)))
    order = ["1", "2–10", "11–100", "101–1k", ">1k"]
    print("**grb/bfs latency ratio by max frontier width** (median over queries; <1× means GraphBLAS is faster)\n")
    table(["max frontier", "queries"] + [f"t{th}" for th in threads],
          [[k, len(shape[k][threads[0]])] + [f"{st.median(shape[k][th]):.2g}×" for th in threads] for k in order if shape[k]])
    def ratio_by(label, op, bucket_of, order):
        acc = defaultdict(list)
        for q in queries:
            bf, gr = q.get(("bfs", "1")), q.get(("grb", "1"))
            if bf and gr and gr["op"] == op:
                acc[bucket_of(gr)].append((int(gr["median_ns"]), int(bf["median_ns"])))
        print(f"**{label}** (1 thread, median over queries, all sweep graphs)\n")
        table(["bucket", "queries", "bfs", "grb", "grb/bfs"],
              [[k, len(acc[k]), t(st.median(x[1] for x in acc[k])), t(st.median(x[0] for x in acc[k])),
                f"{st.median(x[0] / x[1] for x in acc[k]):.2g}×"] for k in order if acc[k]])

    ratio_by("union_ancestors by seed count", "union", lambda r: r["seeds"], ["1", "10", "100", "1000"])
    ratio_by("origin of a new tx's inputs, by input count", "origin", lambda r: r["seeds"], ["10", "20"])
    jb = lambda r: "0" if float(r["jaccard"]) == 0 else "(0, 0.25]" if float(r["jaccard"]) <= 0.25 else \
        "(0.25, 0.75]" if float(r["jaccard"]) <= 0.75 else "(0.75, 1]"
    ratio_by("common_ancestors by shared ancestry (Jaccard of the two ancestor sets)", "common", jb,
             ["0", "(0, 0.25]", "(0.25, 0.75]", "(0.75, 1]"])
    print("**Cost per BFS level** (median latency / (levels + 1), 1 thread; ancestors, descendants, union and origin)\n")
    table(["sweep", "bfs per level", "grb per level"],
          [[s, t(st.median(x[1] for x in v)), t(st.median(x[0] for x in v))] for s, v in per_level.items()])


if __name__ == "__main__":
    build_tables()
    criterion_tables()
    sweep_tables()
