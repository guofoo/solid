"""Check Item 9: price, coarsest steps, engineer's two changelog sentences, and CPU cost."""
import csv
from pathlib import Path

T = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dw/tables")

def load(name):
    p = T / name
    if not p.exists():
        return []
    with p.open() as f:
        return list(csv.DictReader(f, delimiter="\t"))

def check_cpu():
    tr = {r["part"]: r for r in load("trial-item9-cpu.tsv")}
    ba = {r["part"]: r for r in load("base-item9-cpu.tsv")}
    if not tr or not ba:
        print("CPU tables not both present yet.")
        return
    tot_b, tot_t = 0.0, 0.0
    print("=== Item 9 CPU cost (process CPU seconds) ===")
    for k in sorted(tr):
        b = ba.get(k)
        if not b:
            continue
        cb, ct = float(b["cpu_secs"]), float(tr[k]["cpu_secs"])
        tot_b += cb
        tot_t += ct
        ratio = ct / cb if cb > 0 else 0.0
        print(f"  {k:28s}: base={cb:.4f}s ({b['route']}) -> trial={ct:.4f}s ({tr[k]['route']}) ratio={ratio:.4f}x")
    print(f"  TOTAL: base={tot_b:.4f}s -> trial={tot_t:.4f}s ratio={tot_t/tot_b:.4f}x ({(tot_t/tot_b - 1)*100:+.2f}%)")

def check_price_all():
    for item in ("item2", "item3", "item4", "item5"):
        tr_rows = load(f"trial-{item}.tsv")
        ba_rows = load(f"base-{item}.tsv")
        if not tr_rows or not ba_rows:
            continue
        key_fn = (lambda r: (r["case"], r.get("pass", "")))
        tr = {key_fn(r): r for r in tr_rows}
        ba = {key_fn(r): r for r in ba_rows}
        finer, coarser, same_out, diff_out = [], [], 0, []
        for k, r in tr.items():
            b = ba.get(k)
            if not b:
                continue
            cname = k[0]
            is_out = cname.endswith("-0.000100") or cname.endswith("+0.000100") or cname.endswith("+0.000000") or cname.endswith("_out")
            if is_out:
                if r["route"] == b["route"] and r.get("v_step") == b.get("v_step") and r.get("a_step") == b.get("a_step") and r["v_raw"] == b["v_raw"]:
                    same_out += 1
                else:
                    diff_out.append((k, b["route"], r["route"], b.get("v_step"), r.get("v_step"), b.get("a_step"), r.get("a_step")))
            if r["route"] == "exact" and b["route"] == "exact":
                vt, vb = float(r["v_step"]), float(b["v_step"])
                if vt < vb:
                    finer.append((k, vb, vt, float(b["v_err"]), float(r["v_err"])))
                elif vt > vb:
                    coarser.append((k, vb, vt, float(b["v_err"]), float(r["v_err"])))
        print(f"=== Item 9 price ({item}): out_same={same_out}, out_diff={len(diff_out)}, finer={len(finer)}, coarser={len(coarser)} ===")
        if diff_out:
            print("  out_diff:", diff_out[:5])
        if finer:
            finer.sort(key=lambda x: x[1] / x[2], reverse=True)
            print("  best finer (base->trial step):", [(x[0][0], x[1], x[2]) for x in finer[:6]])
        if coarser:
            coarser.sort(key=lambda x: x[2], reverse=True)
            print("  coarsest (base->trial step):", [(x[0][0], x[1], x[2]) for x in coarser[:8]])

if __name__ == "__main__":
    check_cpu()
    check_price_all()
