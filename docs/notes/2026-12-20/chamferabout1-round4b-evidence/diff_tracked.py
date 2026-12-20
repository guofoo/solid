import csv

base = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/round4b"
rm = list(csv.DictReader(open(f"{base}/tracked_main.tsv"), delimiter="\t"))
rh = list(csv.DictReader(open(f"{base}/tracked_head.tsv"), delimiter="\t"))
assert len(rm) == len(rh), (len(rm), len(rh))

diffs = []
st_counts = {}
fin_total = 0
off0_total = 0
for a, b in zip(rm, rh):
    assert (a["file"], a["body_id"]) == (b["file"], b["body_id"])
    st_counts[a["status"]] = st_counts.get(a["status"], 0) + 1
    if a["has_finish"] == "true":
        fin_total += 1
    if a["has_off_origin_finish"] == "true":
        off0_total += 1
    fields = ["status", "closed", "volume", "area", "sentence"]
    changed = [k for k in fields if a[k] != b[k]]
    if changed:
        diffs.append((a, b, changed))

print(f"total_rows={len(rm)} status_counts={st_counts} has_finish={fin_total} has_off_origin_finish={off0_total}")
print(f"differing_rows={len(diffs)}")
with open(f"{base}/tracked_diff.tsv", "w") as out:
    out.write(
        "file\tbody_id\tbody_name\thas_finish\thas_off_origin_finish\tchanged_fields\t"
        "main_status\thead_status\tmain_closed\thead_closed\tmain_vol\thead_vol\tdvol\t"
        "main_area\thead_area\tdarea\tmain_sentence\thead_sentence\n"
    )
    for a, b, ch in diffs:
        dv = ""
        da = ""
        try:
            dv = f"{float(b['volume']) - float(a['volume']):+.6e}"
        except Exception:
            pass
        try:
            da = f"{float(b['area']) - float(a['area']):+.6e}"
        except Exception:
            pass
        print(
            f"  {a['file']} #{a['body_id']} ({a['body_name']}) "
            f"fin={a['has_finish']} off0={a['has_off_origin_finish']} ch={ch}"
        )
        print(
            f"    main: st={a['status']} cl={a['closed']} vol={a['volume']} "
            f"area={a['area']} msg={a['sentence']}"
        )
        print(
            f"    head: st={b['status']} cl={b['closed']} vol={b['volume']} "
            f"area={b['area']} msg={b['sentence']}"
        )
        out.write(
            "\t".join(
                [
                    a["file"],
                    a["body_id"],
                    a["body_name"],
                    a["has_finish"],
                    a["has_off_origin_finish"],
                    ",".join(ch),
                    a["status"],
                    b["status"],
                    a["closed"],
                    b["closed"],
                    a["volume"],
                    b["volume"],
                    dv,
                    a["area"],
                    b["area"],
                    da,
                    a["sentence"],
                    b["sentence"],
                ]
            )
            + "\n"
        )
