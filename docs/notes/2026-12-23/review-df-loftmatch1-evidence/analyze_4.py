DIR = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-df"

def read_routes(path):
    routes = {}
    cur = None
    with open(path) as f:
        for line in f:
            line = line.strip()
            if line.startswith("DF_CASE "):
                parts = line.split()
                cur = (parts[1], parts[2])
                routes[cur] = []
            elif line.startswith("DF_ROUTE ") and cur is not None:
                routes[cur].append(line.split(" ", 1)[1])
    return routes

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

routes = read_routes(f"{DIR}/item4_routes.log")
ord4, tr = read_tsv(f"{DIR}/item4_trial.tsv")
_, ba = read_tsv(f"{DIR}/item4_base.tsv")

for grp in ["4A", "4B"]:
    print(f"\n================ GROUP {grp} ================")
    total = 0
    arm_entered = 0
    arm_built = 0
    arm_miss_step = []
    arm_miss_doubt = []
    out_of_step = []
    trial_refused_base_built = []
    for k in ord4:
        if k[0] != grp:
            continue
        total += 1
        t = tr[k]
        b = ba[k]
        rlist = routes.get(k, [])
        rstr = ",".join(rlist) if rlist else ("exact" if t["route"] == "exact" else "none")
        hand = float(t["hand"])
        stock = float(t["stock"])
        is_arm = any(x.startswith("arm_") for x in rlist)
        if is_arm:
            arm_entered += 1
        if t["route"] == "ERR":
            b_ok = False
            if b["route"] != "ERR":
                bvw, bvs = float(b["vw"]), float(b["vs"])
                b_ok = abs(bvw - hand) <= bvs * (1 + 1e-9)
                if b_ok:
                    trial_refused_base_built.append((k[1], hand, b["route"], bvw, bvs, t["reason"]))
            print(f"REFUSED  {k[1]:22s} route={rstr:18s} hand={hand:10.3f} base={b['route']}:{b['vw']}(s={b['vs']}) err={t['reason']}")
        else:
            vw, vs = float(t["vw"]), float(t["vs"])
            sv, se = float(t["sv_val"]), float(t["sv_err"])
            mv = float(t["mesh_vol"])
            in_step = abs(vw - hand) <= vs * (1.0 + 1e-9)
            in_doubt = abs(sv - hand) <= se + 1e-9 * max(1.0, abs(hand))
            if is_arm:
                arm_built += 1
                if not in_step:
                    arm_miss_step.append((k[1], rstr, hand, mv, sv, se, vw, vs))
                if not in_doubt:
                    arm_miss_doubt.append((k[1], rstr, hand, mv, sv, se, vw, vs))
            if not in_step or not in_doubt:
                out_of_step.append((k[1], rstr, hand, mv, sv, se, vw, vs, in_step, in_doubt))
            flag = "OK" if (in_step and in_doubt) else ("MISS-BOTH" if (not in_step and not in_doubt) else ("MISS-DOUBT" if not in_doubt else "MISS-STEP"))
            print(f"{flag:10s} {k[1]:22s} route={rstr:18s} hand={hand:10.3f} mesh={mv:10.3f} sv={sv:10.3f}±{se:<9.4g} vw={vw:10.3f}(s={vs:g}) base={b['route']}:{b['vw']}(s={b['vs']})")
    print(f"--- Group {grp}: total={total}, arm_entered={arm_entered}, arm_built={arm_built}, arm_miss_step={len(arm_miss_step)}, arm_miss_doubt={len(arm_miss_doubt)}, any_miss={len(out_of_step)}, trial_refused_base_ok={len(trial_refused_base_built)} ---")
    for x in arm_miss_step:
        print("  ARM MISS STEP :", x)
    for x in arm_miss_doubt:
        print("  ARM MISS DOUBT:", x)
    for x in trial_refused_base_built:
        print("  TRIAL REFUSED / BASE RIGHT:", x)
