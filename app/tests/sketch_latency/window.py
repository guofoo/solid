"""Drive Return and a timed pointer drag on a hidden GPU window."""
import json
import math
import os
from pathlib import Path
import re
from statistics import median
import subprocess
import sys
import time

HANG_SECONDS = int(os.environ["SOLID_TEST_HANG_SECONDS"])
app, out = map(Path, sys.argv[1:])
remote = app.with_name("solid-remote")
if not remote.exists():
    subprocess.run(["cargo", "build", "--release", "--offline", "-p", "solid-remote-client"],
                   cwd=Path(__file__).resolve().parents[3], check=True)

def staircase(n, separate):
    points = [dict(id=1, at=[0, 0])]
    curves = []
    constraints = [dict(id=1, type="fix", point=1)]

    def relation(kind, **args):
        constraints.append(dict(id=len(constraints)+1, type=kind, **args))

    for i in range(n):
        a = len(points)
        if i and separate:
            points.append(dict(id=a+1, at=points[-1]["at"]))
            relation("coincident", a=a, b=a+1)
            a += 1
        j = i+1
        points.append(dict(id=a+1, at=[10*((j+1)//2), 10*(j//2)]))
        curves.append(dict(id=j, type="line", a=a, b=a+1))
        relation("vertical" if i%2 else "horizontal", curve=j)
        if i%2 == 0:
            relation("length", curve=j, value=10)
    sketch = dict(plane="xz", points=points, curves=curves, constraints=constraints, outlines=[])
    item = dict(id=1, name="Sketch 1", visible=True, color=[123,150,180], position=[0,0,0],
                rotation=[0,0,0], sketch=sketch)
    return dict(format="solid-document", version=10, items=[item])

def samples(log):
    pattern = re.compile(r"\[sketch-time\] (\d+) ([\w-]+)(?: (\d+))?")
    rows = []
    row = None
    for at, name, duration in pattern.findall(log.read_text()):
        at = int(at)
        if name == "Return":
            row = {"start": at}
        elif row is not None:
            row.setdefault(name, []).append((at, int(duration or 0)))
            if name == "present" and "dimension" in row:
                rows.append(row)
                row = None
    return rows

def report(tag, rows, wall):
    assert len(rows) == len(wall), (tag, len(rows), wall)
    def durations(row):
        def ms(k): return sum(d for _,d in row.get(k, []))/1000
        def in_panel(end):
            return any(t-d <= end <= t+3 for t,d in row.get("panel", []))
        panel_mesh = sum(d for t,d in row.get("mesh", []) if in_panel(t))/1000
        return [ms("solve"), ms("inspect"), ms("drawing")-ms("labels")+panel_mesh,
                ms("labels"), ms("panel")-panel_mesh, (row["frame"][0][0]-row["start"])/1000,
                (row["present"][0][0]-row["start"])/1000]
    stages = [durations(row) for row in rows]
    times = list(map(median, zip(*stages)))
    maximum = max(row[-1] for row in stages)
    target = {"20-shared":10, "61-tools":30, "200-shared":100, "200-coincident":300}[tag]
    counts = [sorted(set(len(r.get(k, [])) for r in rows)) for k in ["solve","inspect","mesh","labels","panel"]]
    print(f"{tag:<16} " + " ".join(f"{v:10.3f}" for v in times) +
          f" {maximum:10.3f} {target:7d} {median(wall):10.3f}   calls {counts}", flush=True)

def run(tag, driver):
    path = out/(tag+'.solid')
    log = out/(tag+'.log')
    with log.open("w") as sink:
        proc = subprocess.Popen([app, "--remote", path], stdout=sink, stderr=sink,
                                env=dict(os.environ, MAKEPAD_HIDE_WINDOWS="1", SOLID_SKETCH_TRACE="1"))
        def rc(*args, check=True):
            result = subprocess.run([remote,str(proc.pid),*args],capture_output=True,text=True,timeout=HANG_SECONDS)
            if check: assert result.returncode == 0, (args, result.stdout, result.stderr)
            return result.stdout
        def wait(description, fn):
            until = time.monotonic() + HANG_SECONDS
            while time.monotonic() < until:
                answer = fn()
                if answer: return answer
                assert proc.poll() is None, log.read_text()[-2000:]
                time.sleep(.02)
            raise AssertionError(description+": "+rc("ui")[-2000:])
        def press(name):
            answer = rc("ui","act",f'q=role=button name="{name}"',"press","wait=1")
            assert "handled:" in answer, (name,answer)
        try:
            wait('sketch row', lambda: 'button "Sketch 1"' in rc("ui",check=False))
            press("Sketch 1")
            press("Edit Sketch")
            press(f"{driver} 1 = 10 mm")
            wall = []
            for index, value in enumerate([11,10]*3):
                found = rc("ui","find","role=text_field","nth=2")
                node = re.search(r'#([a-f0-9]+) text_field ="(\d+)"', found)
                assert node and int(node[2])==21-value, found
                rc("ui","type",f"node={node[1]}",f"t={value}","from=0","to=2")
                rc("ui","present","q=role=canvas")
                start = time.monotonic()
                rc("key","c=ReturnKey","wait=1")
                wait(f"dimension {value} mm", lambda: f"{driver} 1 = {value} mm" in rc("ui"))
                wall.append(1000*(time.monotonic()-start))
                wait("presented frame", lambda: len(samples(log)) == index+1)
            report(tag, samples(log), wall)
            if tag=="61-tools":
                press("Pick")
                bounds = rc("ui","find","role=canvas")
                bx, by = map(int, re.search(r"(\d+),(\d+) \d+x\d+",bounds).groups())
                x,y = map(float,re.findall(r"\[sketch-anchor\] ([\d.]+) ([\d.]+)",log.read_text())[-1])
                drag = rc("ui","act","q=role=canvas","drag",f"x={round(x-bx)}",f"y={round(y-by)}",
                          "dx=48","dy=-12","ms=3200","hz=60","legs=9")
                print("61-tools drag",drag.strip(),flush=True)
                positions = [tuple(map(float, row.split())) for row in
                             re.findall(r"\[sketch-drag-frame\] (.*)",log.read_text())]
                following = {(x,y) for x,y,u,v in positions if math.hypot(x-u,y-v)<1e-5}
                # Report drag throughput below; assert that the point visibly followed the cursor.
                assert len(following)>=2 and '"frames"' in drag, (len(following),drag)
                # A redraw at the same snapped coordinate is not visible motion.
                targets = [(u,v) for x,y,u,v in positions if math.hypot(x-u,y-v)<1e-5]
                changes = sum(a != b for a,b in zip(targets,targets[1:]))
                print(f"61-tools drag: {changes} solved target changes in 3.2 s ({changes/3.2:.1f}/s)",flush=True)
                press("Save")
                wait("saved document", lambda: "Saved "+str(path) in rc("ui"))
                saved = json.loads(path.read_text())["items"][0]["sketch"]["points"]
                assert math.dist(saved[0]["at"],[20,20]) > 1, saved[0]
        finally:
            if proc.poll() is None:
                rc("quit")
                proc.wait(timeout=HANG_SECONDS)

print(f"{os.cpu_count()} logical CPUs, load averages {os.getloadavg()}", flush=True)
print("sketch                solve    inspect lines/fill     labels      panel     toDraw  toPresent        max  target   remote+UI   (ms; median of six, max of six presents)",flush=True)
print("Calls per edit in order: solve attempts, inspections, meshes, label passes, panel refreshes.",flush=True)
for n, separate in [(20,False),(61,False),(200,False),(200,True)]:
    tag = "61-tools" if n==61 else f"{n}-" + ("coincident" if separate else "shared")
    if n!=61:
        (out/(tag+".solid")).write_text(json.dumps(staircase(n,separate)))
    run(tag,"Diameter" if n==61 else "Length")
print(f"Load averages after probe {os.getloadavg()}", flush=True)
