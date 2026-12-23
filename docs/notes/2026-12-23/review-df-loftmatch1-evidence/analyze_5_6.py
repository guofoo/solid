DIR = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-df"

def read_tsv(path):
    rows = {}
    order = []
    with open(path) as f:
        hdr = f.readline().rstrip("\n").split("\t")
        for line in f:
            p = line.rstrip("\n").split("\t")
            d = dict(zip(hdr, p))
            k = (d["group"], d["name"])
            rows[k] = d
            order.append(k)
    return order, rows

ord56, tr = read_tsv(f"{DIR}/item56_trial.tsv")
_, ba = read_tsv(f"{DIR}/item56_base.tsv")

for grp in ["5A", "5B", "6A", "6B"]:
    print(f"\n================ GROUP {grp} ================")
    for k in ord56:
        if k[0] != grp:
            continue
        t = tr[k]
        b = ba[k]
        hand = float(t["hand"])
        if t["route"] in ("ERR", "DOC_ERR"):
            tstr = f"{t['route']}: {t['reason']}"
        else:
            vw, vs = float(t["vw"]), float(t["vs"])
            sv, se = float(t["sv_val"]), float(t["sv_err"])
            ok_s = abs(vw - hand) <= vs * (1. + 1e-9)
            ok_e = abs(sv - hand) <= se + 1e-9 * max(1., abs(hand))
            flag = "OK" if ok_s else "OUT"
            tstr = f"{flag}({t['route']}) vw={vw:g}(s={vs:g}) sv={sv:g}±{se:.3g} steps_off={abs(vw-hand)/vs:.3f}"
        if b["route"] in ("ERR", "DOC_ERR"):
            bstr = f"{b['route']}: {b['reason']}"
        else:
            bvw, bvs = float(b["vw"]), float(b["vs"])
            bok = "OK" if abs(bvw - hand) <= bvs * (1. + 1e-9) else "OUT"
            bstr = f"{bok}({b['route']}) vw={bvw:g}(s={bvs:g}) steps_off={abs(bvw-hand)/bvs:.3f}"
        print(f"{k[1]:36s} hand={hand:16.4f} | TRIAL: {tstr} | BASE: {bstr}")
