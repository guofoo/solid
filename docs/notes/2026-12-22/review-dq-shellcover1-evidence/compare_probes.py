#!/usr/bin/env python3
"""Compare probe-base.log and probe-branch.log across Items 1a, 1b, 2, 3, 4, 6a."""
import sys
from pathlib import Path


def parse_sections(path: Path):
    sections = {}
    cur = None
    header = None
    for raw in path.read_text().splitlines():
        if "SECTION\t" in raw:
            cur = raw.split("SECTION\t", 1)[1].strip()
            sections.setdefault(cur, [])
            header = None
            continue
        if cur is None:
            continue
        if raw.startswith("test ") or raw == "ok" or raw.startswith("ITEM1B_TOTAL") or raw.startswith("HAND\t") or raw.startswith("running "):
            continue
        if "\t" not in raw:
            continue
        cols = raw.split("\t")
        if header is None:
            header = cols
            continue
        row = dict(zip(header, cols + [""] * max(0, len(header) - len(cols))))
        sections[cur].append(row)
    return sections


def main():
    base_sec = parse_sections(Path(sys.argv[1]))
    br_sec = parse_sections(Path(sys.argv[2]))

    print("=== ITEM 1A: 15 unsupported ===")
    b15 = {r["id"]: r for r in base_sec.get("item1a_15_unsupported", [])}
    n15 = {r["id"]: r for r in br_sec.get("item1a_15_unsupported", [])}
    for k in n15:
        b, n = b15.get(k, {}), n15[k]
        print(f"  {k}: BASE={b.get('route')} open={b.get('all_open')} V={b.get('vol')} msg={b.get('msg')!r} | BR={n.get('route')} msg={n.get('msg')!r}")

    print("\n=== ITEM 1A: 12 newly refused ===")
    b12 = {(r["id"], r["engine"]): r for r in base_sec.get("item1a_12_newly_refused", [])}
    n12 = {(r["id"], r["engine"]): r for r in br_sec.get("item1a_12_newly_refused", [])}
    for k in n12:
        b, n = b12.get(k, {}), n12[k]
        print(f"  {k[0]} [{k[1]}]: BASE={b.get('route')} open={b.get('all_open')} ({b.get('open_detail')}) V={b.get('vol')} | BR={n.get('route')} msg={n.get('msg')!r}")

    print("\n=== ITEM 1B: Own documents ===")
    b1b = {r["row"]: r for r in base_sec.get("item1b_own_documents", [])}
    n1b = {r["row"]: r for r in br_sec.get("item1b_own_documents", [])}
    print(f"  Total rows: base={len(b1b)}, branch={len(n1b)}")
    regressions = []
    improvements = []
    covered_on_base = []
    covered_on_branch = []
    route_diffs = []
    for k in sorted(n1b.keys()):
        b, n = b1b.get(k, {}), n1b[k]
        br_route, bs_route = n.get("route"), b.get("route")
        br_open, bs_open = n.get("all_open") == "true", b.get("all_open") == "true"
        if bs_route and bs_route != "refused" and not bs_open:
            covered_on_base.append((k, b, n))
        if br_route != "refused" and not br_open:
            covered_on_branch.append((k, b, n))
        if bs_route and bs_route != "refused" and bs_open and br_route == "refused":
            regressions.append((k, b, n))
        if (bs_route == "refused" or not bs_open) and br_route != "refused" and br_open:
            improvements.append((k, b, n))
        if bs_route != br_route:
            route_diffs.append((k, b, n))

    print(f"  REGRESSIONS (base open built -> branch refused): {len(regressions)}")
    for k, b, n in regressions:
        print(f"    {k} {n['shape']} {n['finish']} {n['opens']} t={n['wall']} p={n['place']}: BASE={b.get('route', 'MISSING')} V={b.get('vol', '')} open={b.get('open_detail', '')} -> BR=refused {n['msg']!r}")
    print(f"  COVERED ON BRANCH (built but !all_open): {len(covered_on_branch)}")
    for k, b, n in covered_on_branch:
        print(f"    {k} {n['shape']} {n['finish']} {n['opens']} t={n['wall']} p={n['place']}: BR={n['route']} V={n['vol']} open={n['open_detail']} | BASE={b.get('route')} open={b.get('open_detail')}")
    print(f"  COVERED ON BASE (built but !all_open): {len(covered_on_base)}")
    for k, b, n in covered_on_base:
        print(f"    {k} {n['shape']} {n['finish']} {n['opens']} t={n['wall']} p={n['place']}: BASE={b.get('route', 'MISSING')} V={b.get('vol', '')} open={b.get('open_detail', '')} -> BR={n['route']} V={n['vol']} open={n['open_detail']} msg={n['msg']!r}")
    print(f"  IMPROVEMENTS (base refused/covered -> branch open built): {len(improvements)}")
    for k, b, n in improvements:
        print(f"    {k} {n['shape']} {n['finish']} {n['opens']} t={n['wall']} p={n['place']}: BASE={b.get('route', 'MISSING')} open={b.get('open_detail', '')} -> BR={n['route']} V={n['vol']} open={n['open_detail']}")
    print(f"  ALL ROUTE DIFFS: {len(route_diffs)}")
    for k, b, n in route_diffs:
        print(f"    {k} {n['shape']} {n['finish']} {n['opens']} t={n['wall']} p={n['place']}: BASE={b.get('route', 'MISSING')} ({b.get('vol', '')}) -> BR={n['route']} ({n['vol']}) msg={n['msg']!r}")

    print("\n=== ITEM 2: Law 2 both sides ===")
    b2 = {(r["case"], r["wall"]): r for r in base_sec.get("item2_law2_both_sides", [])}
    n2 = {(r["case"], r["wall"]): r for r in br_sec.get("item2_law2_both_sides", [])}
    for k in n2:
        b, n = b2.get(k, {}), n2[k]
        print(f"  {k[0]} t={k[1]}: BASE={b.get('route')} V={b.get('vol')} open={b.get('all_open')}({b.get('open_detail')}) msg={b.get('msg')!r} | BR={n.get('route')} V={n.get('vol')} hand={n.get('handV')} diff={n.get('diffV')} step={n.get('stepV')} open={n.get('all_open')}({n.get('open_detail')}) msg={n.get('msg')!r}")

    print("\n=== ITEM 3: Law 1 far out ===")
    b3 = {r["case"]: r for r in base_sec.get("item3_law1_far_out", [])}
    n3 = {r["case"]: r for r in br_sec.get("item3_law1_far_out", [])}
    for k in n3:
        b, n = b3.get(k, {}), n3[k]
        print(f"  {k}: BASE={b.get('route')} wV={b.get('writtenV')} inV={b.get('inV')} inA={b.get('inA')} open={b.get('open')} msg={b.get('msg')!r} | BR={n.get('route')} wV={n.get('writtenV')} sV={n.get('stepV')} inV={n.get('inV')} wA={n.get('writtenA')} sA={n.get('stepA')} inA={n.get('inA')} open={n.get('open')}")

    print("\n=== ITEM 4: Planar fallback limit ===")
    b4 = {(r["case"], r["place"], r["engine"]): r for r in base_sec.get("item4_planar_fallback_limit", [])}
    n4 = {(r["case"], r["place"], r["engine"]): r for r in br_sec.get("item4_planar_fallback_limit", [])}
    for k in n4:
        b, n = b4.get(k, {}), n4[k]
        print(f"  {k[0]} p={k[1]} [{k[2]}]: BASE={b.get('route')} V={b.get('vol')} open={b.get('open')} msg={b.get('msg')!r} | BR={n.get('route')} V={n.get('vol')} open={n.get('open')} msg={n.get('msg')!r}")

    print("\n=== ITEM 6A: shell_far posts ===")
    b6 = {r["case"]: r for r in base_sec.get("item6a_shell_far_posts", [])}
    n6 = {r["case"]: r for r in br_sec.get("item6a_shell_far_posts", [])}
    for k in n6:
        b, n = b6.get(k, {}), n6[k]
        print(f"  {k}: BASE={b.get('route')} V={b.get('V')} open={b.get('open')} reason={b.get('reason')} | BR={n.get('route')} V={n.get('V')}+-{n.get('errV')} A={n.get('A')}+-{n.get('errA')} open={n.get('open')} reason={n.get('reason')}")


if __name__ == "__main__":
    main()
