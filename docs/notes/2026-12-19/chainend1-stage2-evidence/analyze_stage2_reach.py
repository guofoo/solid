import csv
from collections import Counter

p_base = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/stage1_reach.tsv"
p_opt4 = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/chainend1/stage2_reach_opt4.tsv"

with open(p_base) as f:
    base = list(csv.DictReader(f, delimiter="\t"))
with open(p_opt4) as f:
    opt4 = list(csv.DictReader(f, delimiter="\t"))

print(f"Base rows: {len(base)}, Opt4 rows: {len(opt4)}")
assert len(base) == len(opt4), "Row count mismatch!"

base_v = Counter(r["verdict"] for r in base)
opt4_v = Counter(r["verdict"] for r in opt4)
print("\nVerdict counts (base -> opt4):")
for k in sorted(set(base_v) | set(opt4_v)):
    print(f"  {k:22s}: {base_v[k]:4d} -> {opt4_v[k]:4d}")

app_changed = []
fc_changed = []
chain_changed = []
toward_exact = 0
away_from_exact = 0
other_move = 0

for b, o in zip(base, opt4):
    key = (b["corpus"], b["file"], b["item_id"], b["kind"], b["size"])
    assert key == (o["corpus"], o["file"], o["item_id"], o["kind"], o["size"])
    if b["app_status"] != o["app_status"] or b["app_vol"] != o["app_vol"]:
        app_changed.append((b, o))
    if b["fc_status"] != o["fc_status"] or b["fc_vol"] != o["fc_vol"]:
        fc_changed.append((b, o))
    if b["tri_len"] != o["tri_len"] or b["tri_chains"] != o["tri_chains"] or b["verdict"] != o["verdict"]:
        chain_changed.append((b, o))
        try:
            db = abs(float(b["len_diff"]))
            do = abs(float(o["len_diff"]))
            if do < db - 1e-4:
                toward_exact += 1
            elif do > db + 1e-4:
                away_from_exact += 1
            else:
                other_move += 1
        except ValueError:
            other_move += 1

print(f"\napp_status/app_vol changed: {len(app_changed)}")
for b, o in app_changed:
    print(f"  APP {b['file']} #{b['item_id']} {b['kind']} {b['size']}: {b['app_status']}({b['app_vol']}) -> {o['app_status']}({o['app_vol']})")

print(f"\nfc_status/fc_vol changed: {len(fc_changed)}")
for b, o in fc_changed:
    print(f"  FC  {b['file']} #{b['item_id']} {b['kind']} {b['size']}: {b['fc_status']}({b['fc_vol']}) -> {o['fc_status']}({o['fc_vol']}) | err: {b['fc_err']} -> {o['fc_err']}")

print(f"\nChain changed rows: {len(chain_changed)} (toward_exact={toward_exact}, away_from_exact={away_from_exact}, other={other_move})")
for b, o in chain_changed:
    print(f"  CHN {b['corpus']} {b['file']} #{b['item_id']} {b['kind']} {b['size']}: ex={b['ex_len']} tri={b['tri_len']}({b['tri_chains']})->{o['tri_len']}({o['tri_chains']}) diff={b['len_diff']}->{o['len_diff']} v={b['verdict']}->{o['verdict']}")
