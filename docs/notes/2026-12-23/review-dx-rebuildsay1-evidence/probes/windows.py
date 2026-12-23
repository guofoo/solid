#!/usr/bin/env python3
"""Review DX item 6: hidden windows on the trial's release build.

For each of the engineer's two documents and each window width (483, 1320, 1600):
open a hidden window on a copy, resize, press the row, read Properties at every poll
from the press until it settles (the first state with Rebuild against the settled one),
grab the settled frame. On the Watchdog document press Rebuild with the remote's click,
see the build start again (the button goes, the reason gives way) and settle again.
Every wait is bounded by tools/gate/hang-seconds * 2 polls of the remote; every window is
ended with the remote's quit.
"""
import json, os, re, shutil, subprocess, sys, time

TRIAL = "/Users/edwardtan/git/solid-new/.worktrees/new/reviewQm"
OUT = "/private/tmp/claude-501/s/283008210176/scratchpad/opus/review-dx/win"
SRC = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/review-di/win"
SOLID = os.path.join(TRIAL, "target/release/solid")
REMOTE = os.path.join(TRIAL, "target/release/solid-remote")
HANG = int(open(os.path.join(TRIAL, "tools/gate/hang-seconds")).read().strip())
os.makedirs(OUT, exist_ok=True)
LOG = open(os.path.join(OUT, "windows.txt"), "a")


def say(s):
    print(s, flush=True)
    LOG.write(s + "\n")
    LOG.flush()


def rc(pid, *args):
    r = subprocess.run([REMOTE, str(pid), *args], capture_output=True, text=True)
    return r.returncode, r.stdout, r.stderr


def node(pid, path):
    code, out, _ = rc(pid, "ui", "find", f"path={path}", "state=visible", "json=1")
    if code != 0 or not out.strip():
        return None
    try:
        data = json.loads(out)
    except Exception:
        return None
    nodes = [n for t in data.get("trees", []) for n in t.get("nodes", [])] if isinstance(data, dict) else []
    return nodes[0] if nodes else None


def rect(n):
    if not n:
        return None
    b = n.get("bounds") or n.get("rect")
    if isinstance(b, dict):
        return (float(b.get("x", 0)), float(b.get("y", 0)), float(b.get("w", b.get("width", 0))), float(b.get("h", b.get("height", 0))))
    if isinstance(b, list) and len(b) == 4:
        return tuple(float(v) for v in b)
    return None


def props(pid):
    out = {}
    for w in ("build_state", "rebuild", "position_heading", "measure", "status"):
        n = node(pid, w)
        out[w] = ((n.get("name") or n.get("value") or n.get("text") or "") if n else None, rect(n))
    return out


def start(tag, doc, env_extra):
    dst = os.path.join(OUT, f"{tag}.solid.unchecked")
    shutil.copy2(doc, dst)
    data, locks = os.path.join(OUT, f"data-{tag}"), os.path.join(OUT, f"locks-{tag}")
    for d in (data, locks):
        shutil.rmtree(d, ignore_errors=True)
        os.makedirs(d)
    env = dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", SOLID_DATA_DIR=data, SOLID_LOCK_DIR=locks, **env_extra)
    logf = open(os.path.join(OUT, f"{tag}.app.log"), "wb")
    proc = subprocess.Popen([SOLID, "--remote", dst], stdout=logf, stderr=subprocess.STDOUT, env=env)
    pid = None
    for _ in range(HANG * 20):
        if proc.poll() is not None:
            break
        m = re.search(r"\[makepad-remote\]\s+pid=(\d+)", open(os.path.join(OUT, f"{tag}.app.log"), errors="replace").read())
        if m:
            pid = int(m.group(1))
            break
        time.sleep(0.05)
    if pid is None:
        raise RuntimeError(f"{tag}: no remote pid (exit {proc.poll()})")
    for _ in range(HANG * 10):
        code, out, _ = rc(pid, "ui")
        if code == 0 and "3D view" in out:
            break
    return proc, pid, logf


def quit_window(tag, proc, pid, logf):
    code, out, err = rc(pid, "quit")
    ex = proc.wait()
    logf.close()
    gone = subprocess.run(["pgrep", "-f", f"{OUT}/{tag}.solid.unchecked"], capture_output=True, text=True).stdout.strip()
    say(f"  [window] {tag} pid={pid} ended {subprocess.run(['date'], capture_output=True, text=True).stdout.strip()} by quit (rc {code}), process exit {ex}, pgrep after: {gone or 'none'}")


def press_row(pid, name):
    for _ in range(HANG * 10):
        code, out, _ = rc(pid, "ui")
        if code == 0 and f'button "{name}"' in out:
            break
    code, out, err = rc(pid, "ui", "act", f'q=role=button name="{name}"', "press", "wait=1")
    if code != 0 or "handled:" not in out:
        raise RuntimeError(f"press {name!r}: {code} {out!r} {err!r}")


def poll_until(pid, done, what):
    seen = []
    for _ in range(1500):
        p = props(pid)
        seen.append(p)
        if done(p):
            return p, seen
    raise RuntimeError(f"waited 1500 polls for {what}: last {seen[-1] if seen else None}")


def run(tag, doc, row, env_extra, settled_words, press_rebuild):
    say(f"=== {tag}: {os.path.basename(doc)} row {row!r} env {env_extra}")
    for width in (483, 1320, 1600):
        wtag = f"{tag}-{width}"
        proc, pid, logf = start(wtag, doc, env_extra)
        say(f"  [window] {wtag} pid={pid} opened {subprocess.run(['date'], capture_output=True, text=True).stdout.strip()}")
        try:
            code, out, err = rc(pid, "resize", f"w={width}", "h=820")
            say(f"  resize {width}x820: rc {code} {out.strip()[:120]}")
            press_row(pid, row)
            done = (lambda p: settled_words in (p["build_state"][0] or "") and p["rebuild"][1] is not None) if press_rebuild else \
                (lambda p: bool(p["measure"][0]) and "checking" not in (p["build_state"][0] or "") and "checking" not in (p["measure"][0] or "") and "building" not in (p["measure"][0] or ""))
            final, seen = poll_until(pid, done, "the settled panel")
            # let it stand: read three more times, the panel must not move
            after = [props(pid) for _ in range(3)]
            first_rb = next((p for p in seen if p["rebuild"][1] is not None), None)
            ph = lambda p: p["position_heading"][1][1] if p and p["position_heading"][1] else None
            say(f"  settled: bs={final['build_state'][0]!r} bs_rect={final['build_state'][1]} rebuild={final['rebuild'][1]} heading_y={ph(final)}")
            say(f"  first poll with Rebuild: heading_y={ph(first_rb)} rebuild={first_rb['rebuild'][1] if first_rb else None}; 3 reads after: heading_y={[ph(p) for p in after]}")
            say(f"  heading_y over the polls from the press: {sorted(set(ph(p) for p in seen if ph(p) is not None))}")
            code, _, _ = rc(pid, "grab", f"out={OUT}/{wtag}-settled.png")
            say(f"  grab {wtag}-settled.png rc {code}")
            if press_rebuild:
                r = final["rebuild"][1]
                x, y = r[0] + r[2] / 2, r[1] + r[3] / 2
                code, out, err = rc(pid, "click", f"x={x:.0f}", f"y={y:.0f}")
                say(f"  click Rebuild at ({x:.0f},{y:.0f}): rc {code} {out.strip()[:100]}")
                started, seen2 = poll_until(pid, lambda p: p["rebuild"][1] is None, "the build to start again (button gone)")
                say(f"  started again: bs={started['build_state'][0]!r} status={started['status'][0]!r} rebuild={started['rebuild'][1]}")
                again, seen3 = poll_until(pid, lambda p: settled_words in (p["build_state"][0] or "") and p["rebuild"][1] is not None, "the second settle")
                after2 = [props(pid) for _ in range(3)]
                say(f"  settled again: bs={again['build_state'][0]!r} rebuild={again['rebuild'][1]} heading_y={ph(again)}; 3 reads after: {[ph(p) for p in after2]}; status={again['status'][0]!r}")
                code, _, _ = rc(pid, "grab", f"out={OUT}/{wtag}-after-rebuild.png")
                say(f"  grab {wtag}-after-rebuild.png rc {code}")
        except Exception as e:
            say(f"  ERROR {wtag}: {e}")
        finally:
            quit_window(wtag, proc, pid, logf)


if __name__ == "__main__":
    which = sys.argv[1:] or ["watchdog", "ordinary"]
    if "watchdog" in which:
        run("watchdog", os.path.join(SRC, "s2-shell-5row-all.solid.unchecked"), "Shell 1", {"SOLID_TEST_HANG_SECONDS": "1"}, "elapsed time limit", True)
    if "ordinary" in which:
        run("ordinary", os.path.join(SRC, "s2-ordinary.solid.unchecked"), "Part 1", {}, "", False)
