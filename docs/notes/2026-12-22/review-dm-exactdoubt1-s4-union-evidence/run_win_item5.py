import datetime, json, os, re, shutil, subprocess, sys, time

D = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-dm"
TREES = [
    ("before", "/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm"),
    ("trial",  "/Users/edwardtan/git/solid-new/.worktrees/new/reviewQ"),
]
PARTS = [
    ("ordinary", "Box 1"),
    ("plate28m", "Box 1"),
    ("chamfer_link2_1e7_back", "Mirror 1"),
]

def walk_nodes(obj, out):
    if isinstance(obj, dict):
        out.append(obj)
        for v in obj.values():
            walk_nodes(v, out)
    elif isinstance(obj, list):
        for v in obj:
            walk_nodes(v, out)

def get_ui_json(remote, pid):
    r = subprocess.run([remote, str(pid), "ui", "json=1"], capture_output=True, text=True)
    if r.returncode != 0 or not r.stdout.strip():
        return None
    try:
        return json.loads(r.stdout)
    except Exception:
        return None

def collect_strings(js):
    nodes = []
    walk_nodes(js, nodes)
    out = []
    for n in nodes:
        role = str(n.get("role", ""))
        nid = str(n.get("id", ""))
        for k in ("text", "name", "value", "label"):
            v = n.get(k)
            if isinstance(v, str) and v.strip():
                out.append((role, nid, k, v.strip()))
    return out

def run_one(tree_name, tree_path, part, row_name):
    app = f"{tree_path}/target/release/solid"
    remote = f"{tree_path}/target/release/solid-remote"
    run_id = f"{tree_name}_{part}"
    win_files = f"{D}/win_files"
    data_dir = f"{D}/win_data/{run_id}"
    lock_dir = f"{D}/win_locks/{run_id}"
    log_dir = f"{D}/win_logs"
    for p in (win_files, data_dir, lock_dir, log_dir):
        os.makedirs(p, exist_ok=True)
    log_path = f"{log_dir}/{run_id}.log"
    part_copy = f"{win_files}/{run_id}.solid"
    shutil.copyfile(f"{D}/parts/{part}.solid", part_copy)

    env = os.environ.copy()
    env["MAKEPAD_HIDE_WINDOWS"] = "1"
    env["SOLID_DATA_DIR"] = data_dir
    env["SOLID_LOCK_DIR"] = lock_dir

    start_str = datetime.datetime.now().strftime("%a %b %d %H:%M:%S PST %Y")
    t0 = time.monotonic()
    log_f = open(log_path, "w")
    proc = subprocess.Popen([app, "--remote", part_copy], env=env, stdout=log_f, stderr=subprocess.STDOUT)
    pid = None
    quit_out = ""
    try:
        while time.monotonic() - t0 < 60:
            log_f.flush()
            with open(log_path) as rf:
                content = rf.read()
            m = re.search(r"\[makepad-remote\] pid=(\d+)", content)
            if m:
                pid = int(m.group(1))
                break
            if proc.poll() is not None:
                raise RuntimeError(f"{run_id} exited early with {proc.returncode}: {content}")
            time.sleep(0.1)
        if pid is None:
            raise RuntimeError(f"{run_id} did not announce remote pid")

        # Wait until row button is pressable
        pressed = False
        deadline = time.monotonic() + 60
        while time.monotonic() < deadline:
            r = subprocess.run([remote, str(pid), "ui", "act", f'q=role=button name="{row_name}"', "press", "wait=1"], capture_output=True, text=True)
            if r.stdout.strip().startswith("handled:"):
                pressed = True
                break
            time.sleep(0.15)
        if not pressed:
            u = subprocess.run([remote, str(pid), "ui"], capture_output=True, text=True)
            print(f"WARN {run_id}: could not press {row_name}; ui=\n{u.stdout[:1200]}")
            return

        # Poll ui json=1 until volume, area, centre are present and settled
        settled = None
        last_strs = []
        deadline = time.monotonic() + 90
        while time.monotonic() < deadline:
            js = get_ui_json(remote, pid)
            if js is not None:
                strs = collect_strings(js)
                last_strs = strs
                vals = [v for _, _, _, v in strs]
                has_vol = any("mm3" in v for v in vals)
                has_area = any("mm2" in v for v in vals)
                has_centre = any("centre" in v.lower() for v in vals)
                checking = any("checking exact" in v.lower() or "building" in v.lower() for v in vals)
                if has_vol and has_area and has_centre and not checking:
                    settled = strs
                    with open(f"{log_dir}/{run_id}.json", "w") as jf:
                        json.dump(js, jf, indent=2)
                    break
            time.sleep(0.15)

        print(f"=== {run_id} (start={start_str}, pid={pid}) ===")
        show = settled if settled is not None else last_strs
        if settled is None:
            print("  [TIMED OUT waiting for settled props]")
        seen = set()
        for role, nid, k, v in show:
            if any(tok in v.lower() for tok in ("mm3", "mm2", "centre", "mass", "exact", "approximate", "about", "volume", "area")) and v not in seen:
                seen.add(v)
                print(f"  [{role}:{nid}.{k}] {v}")
    finally:
        if pid is not None:
            qr = subprocess.run([remote, str(pid), "quit"], capture_output=True, text=True)
            quit_out = (qr.stdout.strip() + " " + qr.stderr.strip()).strip()
        try:
            proc.wait(timeout=30)
        except subprocess.TimeoutExpired:
            print(f"ERROR {run_id}: pid {pid} did not quit within 30s!", file=sys.stderr)
        log_f.close()
        dt = time.monotonic() - t0
        print(f"  -> ended via solid-remote {pid} quit ({quit_out}); exit={proc.returncode}; elapsed={dt:.1f}s")

for tree_name, tree_path in TREES:
    for part, row_name in PARTS:
        run_one(tree_name, tree_path, part, row_name)
