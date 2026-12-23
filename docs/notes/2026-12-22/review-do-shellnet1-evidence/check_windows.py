#!/usr/bin/env python3
import json, os, re, shutil, subprocess, time

OUT = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-do"
TREES = [
    ("trial", "/Users/edwardtan/git/solid-new/.worktrees/new/reviewRm/target/release"),
    ("main",  "/Users/edwardtan/git/solid-new/.worktrees/new/chamferM/target/release"),
]
DOCS = [
    ("y262160", f"{OUT}/post_262160.solid"),
    ("y3500000", f"{OUT}/post_3500000.solid"),
]

def rc(remote_bin, pid, *args):
    p = subprocess.run([remote_bin, str(pid), *args], capture_output=True, text=True, timeout=30)
    return p.returncode, p.stdout, p.stderr

def get_nodes(remote_bin, pid):
    code, out, _ = rc(remote_bin, pid, "ui", "find", "state=visible", "json=1")
    if code != 0:
        return []
    try:
        data = json.loads(out)
        return data.get("trees", [{}])[0].get("nodes", [])
    except Exception:
        return []

def run_one(tree, bin_dir, doc_tag, src_doc):
    tag = f"{tree}_{doc_tag}"
    work = f"{OUT}/win_{tag}"
    os.makedirs(work, exist_ok=True)
    data_dir = f"{work}/data"
    lock_dir = f"{work}/locks"
    os.makedirs(data_dir, exist_ok=True)
    os.makedirs(lock_dir, exist_ok=True)
    doc_copy = f"{work}/doc.solid"
    shutil.copy2(src_doc, doc_copy)
    log_path = f"{work}/app.log"
    solid_bin = f"{bin_dir}/solid"
    remote_bin = f"{bin_dir}/solid-remote"

    env = os.environ.copy()
    env["MAKEPAD_HIDE_WINDOWS"] = "1"
    env["SOLID_DATA_DIR"] = data_dir
    env["SOLID_LOCK_DIR"] = lock_dir

    print(f"=== {tag}: launching {solid_bin} --remote {doc_copy} ===", flush=True)
    log_f = open(log_path, "w")
    proc = subprocess.Popen([solid_bin, "--remote", doc_copy], stdout=log_f, stderr=subprocess.STDOUT, env=env)
    pid = None
    try:
        for _ in range(120):
            if proc.poll() is not None:
                break
            with open(log_path) as f:
                txt = f.read()
            m = re.search(r"\[makepad-remote\] pid=(\d+)", txt)
            if m:
                pid = int(m.group(1))
                break
            time.sleep(0.25)
        if pid is None:
            print(f"ERROR {tag}: did not see [makepad-remote] pid; proc.poll={proc.poll()}")
            return
        print(f"  started pid={pid}", flush=True)

        shell_clicked = False
        final_nodes = []
        for turn in range(120):
            nodes = get_nodes(remote_bin, pid)
            if not shell_clicked:
                for n in nodes:
                    if n.get("name") == "Shell 1" and "object_list" in n.get("path", ""):
                        b = n.get("bounds")
                        if b and len(b) == 4:
                            cx = int(b[0] + b[2] / 2)
                            cy = int(b[1] + b[3] / 2)
                            rc(remote_bin, pid, "click", f"x={cx}", f"y={cy}")
                            shell_clicked = True
                            print(f"  turn {turn}: clicked Shell 1 at ({cx},{cy})", flush=True)
                            break
            prop_texts = [
                n.get("text") or n.get("value") or n.get("name") or ""
                for n in nodes
                if "property_scroll" in n.get("path", "")
            ]
            joined = " | ".join(t for t in prop_texts if t)
            if shell_clicked and ("mm3" in joined or "mm³" in joined) and "still being built" not in joined and "checking exact geometry" not in joined and "Building" not in joined and "Working" not in joined:
                time.sleep(0.5)
                final_nodes = get_nodes(remote_bin, pid)
                print(f"  turn {turn}: Properties settled!", flush=True)
                break
            final_nodes = nodes
            time.sleep(0.5)

        with open(f"{work}/ui_props.json", "w") as jf:
            json.dump(final_nodes, jf, indent=2)
        for n in final_nodes:
            p = n.get("path", "")
            if "property_scroll" in p or "status_line.status" in p:
                name = n.get("name", "")
                val = n.get("value", "")
                txt = n.get("text", "")
                if name or val or txt:
                    print(f"  [{p}] role={n.get('role')} name={name!r} val={val!r} text={txt!r}", flush=True)
    finally:
        if pid is not None:
            code, out, err = rc(remote_bin, pid, "quit")
            print(f"  quit rc={code} out={out.strip()} err={err.strip()}", flush=True)
        try:
            exit_code = proc.wait(timeout=30)
            print(f"  exited cleanly with code={exit_code}", flush=True)
        except subprocess.TimeoutExpired:
            print(f"  WARNING: process {proc.pid} did not exit within 30s after quit", flush=True)
        log_f.close()

for tree, bin_dir in TREES:
    for doc_tag, src_doc in DOCS:
        run_one(tree, bin_dir, doc_tag, src_doc)
