"""Run a probe in N shards (one thread each, at most 4 at once), each under a CPU limit; print the
start, exit, CPU seconds (user+sys from wait4) and wall seconds of each shard.
Usage: python3 -I run.py <label> <cpu-limit-s> <shards> <cmd...with {k} for the shard and {n} for shards>"""
import os, resource, subprocess, sys, time
label, limit, n = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
cmd = sys.argv[4:]
def lim():
    resource.setrlimit(resource.RLIMIT_CPU, (limit, limit))
procs = []
t0 = time.monotonic()
print(label, 'start', time.strftime('%c'), flush=True)
for k in range(n):
    c = [a.replace('{k}', str(k)).replace('{n}', str(n)) for a in cmd]
    out = c.pop() if c[-1].startswith('>') else None
    f = open(out[1:], 'w') if out else None
    ef = open(f'{os.environ.get("EA_ERR", ".")}/{label}-{k}.err', 'w+')
    procs.append((k, subprocess.Popen(c, stdout=f or subprocess.DEVNULL, stderr=ef, preexec_fn=lim), ef))
total = 0.
for k, p, ef in procs:
    _, status, ru = os.wait4(p.pid, 0)
    ef.seek(0); err = ef.read()[-400:]
    cpu = ru.ru_utime + ru.ru_stime
    total += cpu
    print(f'{label} shard {k} exit {os.waitstatus_to_exitcode(status)} cpu {cpu:.2f}', err.strip().replace("\n", " | ")[:300], flush=True)
print(f'{label} end {time.strftime("%c")} total_cpu {total:.2f} wall {time.monotonic()-t0:.1f}', flush=True)
