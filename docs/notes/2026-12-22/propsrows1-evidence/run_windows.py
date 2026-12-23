#!/usr/bin/env python3
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import time
import zlib

WORKTREE = "/Users/edwardtan/git/solid-new/.worktrees/new/trialC"
OUT_DIR = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/propsrows1/win"
REVIEW_DI_WIN = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-di/win"
SOLID = os.path.join(WORKTREE, "target/release/solid")
REMOTE = os.path.join(WORKTREE, "target/release/solid-remote")

os.makedirs(OUT_DIR, exist_ok=True)


def remote_cmd(pid, *args):
    res = subprocess.run(
        [REMOTE, str(pid), *args],
        capture_output=True,
        text=True,
        timeout=30,
    )
    return res.returncode, res.stdout, res.stderr


def start_window(tag, part_copy, extra_env=None):
    data_dir = os.path.join(OUT_DIR, f"data-{tag}")
    lock_dir = os.path.join(OUT_DIR, f"locks-{tag}")
    shutil.rmtree(data_dir, ignore_errors=True)
    shutil.rmtree(lock_dir, ignore_errors=True)
    os.makedirs(data_dir, exist_ok=True)
    os.makedirs(lock_dir, exist_ok=True)
    log_path = os.path.join(OUT_DIR, f"{tag}.app.log")
    env = os.environ.copy()
    env["MAKEPAD_HIDE_WINDOWS"] = "1"
    env["SOLID_DATA_DIR"] = data_dir
    env["SOLID_LOCK_DIR"] = lock_dir
    if extra_env:
        env.update(extra_env)
    opened_at = time.strftime("%H:%M:%S")
    log_f = open(log_path, "wb")
    proc = subprocess.Popen(
        [SOLID, "--remote", part_copy],
        stdout=log_f,
        stderr=subprocess.STDOUT,
        env=env,
    )
    pid = None
    for _ in range(150):
        if proc.poll() is not None:
            break
        with open(log_path, "rb") as rf:
            txt = rf.read().decode("utf-8", errors="replace")
        m = re.search(r"\[makepad-remote\]\s+pid=(\d+)", txt)
        if m:
            pid = int(m.group(1))
            break
        time.sleep(0.1)
    if pid is None:
        log_f.close()
        raise RuntimeError(f"{tag}: failed to read remote pid (poll={proc.poll()})")
    for _ in range(100):
        rc, out, _ = remote_cmd(pid, "ui")
        if rc == 0 and "3D view" in out:
            break
        time.sleep(0.1)
    return proc, pid, log_f, opened_at


def quit_window(tag, proc, pid, log_f, opened_at):
    rc, _, _ = remote_cmd(pid, "quit")
    try:
        exit_code = proc.wait(timeout=30)
    finally:
        log_f.close()
    ended_at = time.strftime("%H:%M:%S")
    print(f"[WINDOW] tag={tag} pid={pid} opened={opened_at} ended={ended_at} quit_rc={rc} proc_exit={exit_code}", flush=True)
    return rc, exit_code


def press_row(pid, name):
    for _ in range(80):
        rc, out, _ = remote_cmd(pid, "ui")
        if rc == 0 and f'button "{name}"' in out:
            break
        time.sleep(0.05)
    rc, out, err = remote_cmd(pid, "ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
    if rc != 0 or "handled:" not in out:
        raise RuntimeError(f"press {name!r} failed ({rc}): out={out!r} err={err!r}")


def find_widget_json(pid, path):
    rc, out, _ = remote_cmd(pid, "ui", "find", f"path={path}", "state=visible", "json=1")
    if rc != 0 or not out.strip():
        return None
    try:
        data = json.loads(out)
    except Exception:
        return None
    nodes = data if isinstance(data, list) else data.get("nodes") or data.get("matches") or ([data] if isinstance(data, dict) else [])
    if not nodes:
        return None
    return nodes[0]


def find_widget_compact(pid, path):
    rc, out, _ = remote_cmd(pid, "ui", "find", f"path={path}", "state=visible")
    if rc != 0:
        return None, None
    for line in out.splitlines():
        m = re.search(r'(-?\d+(?:\.\d+)?),(-?\d+(?:\.\d+)?)\s+(\d+(?:\.\d+)?)x(\d+(?:\.\d+)?)', line)
        if m:
            rect = tuple(float(x) for x in m.groups())
            tm = re.search(r'"([^"]*)"', line)
            text = tm.group(1) if tm else ""
            return text, rect
    return None, None


def read_widget(pid, path):
    node = find_widget_json(pid, path)
    if node:
        text = node.get("name") or node.get("value") or node.get("text") or ""
        b = node.get("bounds") or node.get("rect")
        rect = None
        if isinstance(b, dict):
            rect = (float(b.get("x", 0)), float(b.get("y", 0)), float(b.get("w", b.get("width", 0))), float(b.get("h", b.get("height", 0))))
        elif isinstance(b, list) and len(b) == 4:
            rect = tuple(float(v) for v in b)
        if rect is None:
            _, rect = find_widget_compact(pid, path)
        return text, rect
    return find_widget_compact(pid, path)


def dump_props(pid):
    info = {}
    for wid in ("measure", "body_mass", "mass_note", "build_state", "rebuild", "position_heading", "pos_x", "pos_y", "pos_z", "rot_x", "rot_y", "rot_z", "density"):
        t, r = read_widget(pid, wid)
        info[wid] = {"text": t or "", "rect": r}
    return info


def grab(pid, path):
    rc, _, err = remote_cmd(pid, "grab", f"out={path}")
    if rc != 0:
        raise RuntimeError(f"grab {path} failed ({rc}): {err}")


def decode_png(path):
    with open(path, "rb") as f:
        data = f.read()
    assert data[:8] == b"\x89PNG\r\n\x1a\n"
    pos = 8
    w = h = bit_depth = color_type = None
    idat = bytearray()
    while pos < len(data):
        length, ctype = struct.unpack(">I4s", data[pos : pos + 8])
        chunk = data[pos + 8 : pos + 8 + length]
        pos += 12 + length
        if ctype == b"IHDR":
            w, h, bit_depth, color_type = struct.unpack(">IIBB", chunk[:10])
        elif ctype == b"IDAT":
            idat.extend(chunk)
        elif ctype == b"IEND":
            break
    assert bit_depth == 8 and color_type in (2, 6), f"unsupported PNG {bit_depth}/{color_type}"
    bpp = 4 if color_type == 6 else 3
    raw = zlib.decompress(bytes(idat))
    stride = w * bpp
    out = bytearray(h * stride)
    prev = bytes(stride)
    for row in range(h):
        ftype = raw[row * (stride + 1)]
        line = bytearray(raw[row * (stride + 1) + 1 : (row + 1) * (stride + 1)])
        if ftype == 1:
            for i in range(bpp, stride):
                line[i] = (line[i] + line[i - bpp]) & 0xFF
        elif ftype == 2:
            for i in range(stride):
                line[i] = (line[i] + prev[i]) & 0xFF
        elif ftype == 3:
            for i in range(stride):
                a = line[i - bpp] if i >= bpp else 0
                line[i] = (line[i] + ((a + prev[i]) >> 1)) & 0xFF
        elif ftype == 4:
            for i in range(stride):
                a = line[i - bpp] if i >= bpp else 0
                b = prev[i]
                c = prev[i - bpp] if i >= bpp else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if (pa <= pb and pa <= pc) else (b if pb <= pc else c)
                line[i] = (line[i] + pr) & 0xFF
        out[row * stride : (row + 1) * stride] = line
        prev = bytes(line)
    return w, h, bpp, bytes(out)


def diff_region(p1, p2, x0, y0, x1, y1):
    w1, h1, bpp1, d1 = decode_png(p1)
    w2, h2, bpp2, d2 = decode_png(p2)
    if (w1, h1, bpp1) != (w2, h2, bpp2):
        return -1, ((w1, h1), (w2, h2))
    sx = w1 // 1320 if w1 % 1320 == 0 else 1
    sy = h1 // 820 if h1 % 820 == 0 else 1
    rx0, ry0, rx1, ry1 = x0 * sx, y0 * sy, min(x1 * sx, w1), min(y1 * sy, h1)
    diff = 0
    for y in range(ry0, ry1):
        row_off = y * w1 * bpp1
        s1 = d1[row_off + rx0 * bpp1 : row_off + rx1 * bpp1]
        s2 = d2[row_off + rx0 * bpp1 : row_off + rx1 * bpp1]
        if s1 != s2:
            for x in range(0, len(s1), bpp1):
                if s1[x : x + bpp1] != s2[x : x + bpp1]:
                    diff += 1
    return diff, (w1, h1)


def run_settle_window(tag, src_part, want_row, want_settled_substr, extra_env=None, max_wait_s=60):
    dst = os.path.join(OUT_DIR, f"{tag}.solid.unchecked")
    shutil.copy2(src_part, dst)
    proc, pid, log_f, opened_at = start_window(tag, dst, extra_env=extra_env)
    try:
        press_row(pid, want_row)
        pre_png = os.path.join(OUT_DIR, f"{tag}-preview.png")
        pre_props = dump_props(pid)
        grab(pid, pre_png)
        settled_props = pre_props
        for _ in range(int(max_wait_s * 10)):
            settled_props = dump_props(pid)
            bs = settled_props["build_state"]["text"]
            if want_settled_substr in bs:
                break
            time.sleep(0.1)
        time.sleep(0.2)
        settled_props = dump_props(pid)
        post_png = os.path.join(OUT_DIR, f"{tag}-settled.png")
        grab(pid, post_png)
        print(f"=== {tag} (row={want_row!r}) ===", flush=True)
        print(f"  preview bs={pre_props['build_state']['text']!r} bs_rect={pre_props['build_state']['rect']} ph={pre_props['position_heading']['rect']} rb={pre_props['rebuild']['rect']}", flush=True)
        print(f"  settled bs={settled_props['build_state']['text']!r} bs_rect={settled_props['build_state']['rect']} ph={settled_props['position_heading']['rect']} rb={settled_props['rebuild']['rect']}", flush=True)
        if pre_props["position_heading"]["rect"] and settled_props["position_heading"]["rect"]:
            dy = settled_props["position_heading"]["rect"][1] - pre_props["position_heading"]["rect"][1]
            print(f"  position_heading dy={dy:+.2f} px ({dy / 19.2:+.2f} rows)", flush=True)
    finally:
        quit_window(tag, proc, pid, log_f, opened_at)


def run_law1_window(tag, src_part, ref_png, want_row="Part 1"):
    dst = os.path.join(OUT_DIR, f"{tag}.solid.unchecked")
    shutil.copy2(src_part, dst)
    proc, pid, log_f, opened_at = start_window(tag, dst)
    try:
        press_row(pid, want_row)
        for _ in range(300):
            props = dump_props(pid)
            bs = props["build_state"]["text"]
            if "checking exact geometry" not in bs and props["measure"]["text"]:
                break
            time.sleep(0.1)
        time.sleep(0.2)
        out_png = os.path.join(OUT_DIR, f"{tag}-settled.png")
        grab(pid, out_png)
        diff, dims = diff_region(out_png, ref_png, 1070, 0, 1320, 785)
        print(f"=== LAW1 {tag} (row={want_row!r}, dims={dims}) props_pixel_diff_vs_main={diff} ===", flush=True)
    finally:
        quit_window(tag, proc, pid, log_f, opened_at)


def main():
    # 1. Two Shell documents of item 2
    run_settle_window(
        "shell-4row",
        os.path.join(REVIEW_DI_WIN, "s2-shell-4row-all.solid.unchecked"),
        "Shell 1",
        "is thicker than the 3 mm round",
    )
    run_settle_window(
        "shell-6row",
        os.path.join(REVIEW_DI_WIN, "s2-shell-5row-all.solid.unchecked"),
        "Shell 1",
        "is just over the 1 mm round",
    )
    # 2. First Rebuild of item 1 (fresh window, SOLID_TEST_HANG_SECONDS=1 triggers Watchdog + Rebuild on first build)
    run_settle_window(
        "first-rebuild",
        os.path.join(REVIEW_DI_WIN, "s2-shell-5row-all.solid.unchecked"),
        "Shell 1",
        "elapsed time limit",
        extra_env={"SOLID_TEST_HANG_SECONDS": "1"},
        max_wait_s=30,
    )
    # 3. Law 1 on the four ordinary parts at 1320x820 vs main's PNGs from review-di
    run_law1_window(
        "law1-ordinary",
        os.path.join(REVIEW_DI_WIN, "s2-ordinary.solid.unchecked"),
        os.path.join(REVIEW_DI_WIN, "s2-main-ordinary-settled.png"),
        "Part 1",
    )
    run_law1_window(
        "law1-flange",
        os.path.join(WORKTREE, "samples/flange.solid"),
        os.path.join(REVIEW_DI_WIN, "s3-main-flange-body-1320x820.png"),
        "Part 1",
    )
    run_law1_window(
        "law1-bracket",
        os.path.join(WORKTREE, "samples/bracket.solid"),
        os.path.join(REVIEW_DI_WIN, "s3-main-bracket-body-1320x820.png"),
        "Part 1",
    )
    run_law1_window(
        "law1-v034-shaft",
        os.path.join(WORKTREE, "demos/fixtures/v034-shaft.solid"),
        os.path.join(REVIEW_DI_WIN, "s3-main-v034-shaft-body-1320x820.png"),
        "Part 1",
    )


if __name__ == "__main__":
    main()
