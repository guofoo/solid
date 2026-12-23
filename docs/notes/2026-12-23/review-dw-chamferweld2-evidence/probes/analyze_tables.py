"""Compare Review DW trial vs base tables for Items 2, 3, 4, 5, 6, 7, 9."""
import csv
from pathlib import Path

T = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/tables")

def load_tsv(name):
    p = T / name
    if not p.exists():
        return []
    with p.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))

def summary_miss(tag, item):
    rows = load_tsv(f"{tag}-{item}.tsv")
    if not rows:
        return
    exact = [r for r in rows if r["route"] == "exact"]
    about = [r for r in rows if r["route"] == "about"]
    refused = [r for r in rows if r["route"] == "refused"]
    bad = [r for r in rows if r["route"] in ("exact", "about") and not (r["v_ok"] == "true" and r["a_ok"] == "true" and r["c_ok"] == "true")]
    print(f"=== {tag} {item}: total={len(rows)} exact={len(exact)} about={len(about)} refused={len(refused)} misses={len(bad)} ===")
    for r in bad[:30]:
        print(
            f"  MISS {r['case']} ({r.get('pass','')} {r['route']}): "
            f"v={r['v_raw']}±{r['v_err']} hand={r['v_hand']} ok={r['v_ok']} | "
            f"a={r['a_raw']}±{r['a_err']} hand={r['a_hand']} ok={r['a_ok']} | "
            f"c_miss={r['c_miss']}±{r['c_err']} ok={r['c_ok']}"
        )

def compare_price(item):
    tr = {r["case"]: r for r in load_tsv(f"trial-{item}.tsv")}
    ba = {r["case"]: r for r in load_tsv(f"base-{item}.tsv")}
    if not tr or not ba:
        return
    finer, coarser, same_out = [], [], 0
    out_diffs = []
    for k, r in tr.items():
        b = ba.get(k)
        if not b:
            continue
        is_out = k.endswith("-0.000100") or k.endswith("+0.000100") or k.endswith("+0.000000")
        if is_out:
            if r["route"] == b["route"] and r["v_raw"] == b["v_raw"] and r["v_err"] == b["v_err"] and r["a_raw"] == b["a_raw"] and r["a_err"] == b["a_err"]:
                same_out += 1
            else:
                out_diffs.append((k, b["route"], r["route"], b["v_step"], r["v_step"], b["a_step"], r["a_step"]))
        if r["route"] == "exact" and b["route"] == "exact":
            vs_t, vs_b = float(r["v_step"]), float(b["v_step"])
            if vs_t < vs_b:
                finer.append((k, vs_b, vs_t, r["v_err"], b["v_err"]))
            elif vs_t > vs_b:
                coarser.append((k, vs_b, vs_t, r["v_err"], b["v_err"]))
    print(f"=== Price {item}: outside_band_exact_same={same_out}, out_diffs={len(out_diffs)}, finer={len(finer)}, coarser={len(coarser)} ===")
    for x in out_diffs[:10]:
        print("  OUT_DIFF:", x)
    if finer:
        finer.sort(key=lambda x: x[1] / x[2], reverse=True)
        print("  Top finer:", finer[:5])
    if coarser:
        coarser.sort(key=lambda x: x[2], reverse=True)
        print("  Top coarser:", coarser[:10])

def compare_item6(sub):
    tr = {r[next(iter(r.keys()))]: r for r in load_tsv(f"trial-item6-{sub}.tsv")}
    ba = {r[next(iter(r.keys()))]: r for r in load_tsv(f"base-item6-{sub}.tsv")}
    if not tr or not ba:
        return
    diffs = []
    area_only = []
    for k, r in tr.items():
        b = ba.get(k)
        if not b:
            continue
        if r == b:
            continue
        vol_same = (r["route"] == b["route"] and r["v_raw"] == b["v_raw"] and r["v_shown"] == b["v_shown"] and r["v_err"] == b["v_err"] and r["v_step"] == b["v_step"] and r["reason"] == b["reason"])
        if vol_same:
            area_only.append((k, b["route"], b["a_err"], r["a_err"], b["a_step"], r["a_step"]))
        else:
            diffs.append((k, b["route"], r["route"], b["v_err"], r["v_err"], b["a_err"], r["a_err"], b["reason"], r["reason"]))
    print(f"=== Item 6 ({sub}): total={len(tr)} identical={len(tr)-len(diffs)-len(area_only)} area_only_diffs={len(area_only)} other_diffs={len(diffs)} ===")
    for x in area_only[:20]:
        print("  AREA_DIFF:", x)
    for x in diffs[:20]:
        print("  DIFF:", x)

def compare_item7():
    tr = {r["case"]: r for r in load_tsv("trial-item7-triangles.tsv")}
    ba = {r["case"]: r for r in load_tsv("base-item7-triangles.tsv")}
    if not tr or not ba:
        return
    print(f"=== Item 7 (from-triangles): total={len(tr)} ===")
    t_about = 0
    t_miss = 0
    b_miss = 0
    coarser = []
    for k, r in tr.items():
        b = ba.get(k)
        if r["route"] == "about":
            t_about += 1
            if r["a_ok"] != "true" or r["v_ok"] != "true":
                t_miss += 1
                print("  TRIAL_MISS:", k, r)
        if b and b["route"] == "about":
            if b["a_ok"] != "true" or b["v_ok"] != "true":
                b_miss += 1
        if b and r["route"] == "about" and b["route"] == "about":
            if float(r["a_err"]) > float(b["a_err"]) * 1.0001:
                coarser.append((k, r["angle"], r["size"], b["a_raw"], b["a_err"], b["a_step"], r["a_raw"], r["a_err"], r["a_step"], r["a_hand"]))
    print(f"  about_rows={t_about}, trial_misses={t_miss}, base_misses={b_miss}, area_coarser={len(coarser)}")
    for x in coarser:
        print("  AREA_PRICE:", x)

if __name__ == "__main__":
    for item in ("item2", "item3", "item4", "item5"):
        summary_miss("trial", item)
        summary_miss("base", item)
    for item in ("item2", "item3"):
        compare_price(item)
    compare_item6("ordinary")
    compare_item6("tracked")
    compare_item7()
