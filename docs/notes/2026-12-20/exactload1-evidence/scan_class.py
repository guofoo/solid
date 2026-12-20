#!/usr/bin/env python3
"""Scan crates/model/tests and crates/engine/tests for every test asserting a body exact from MeshEngine::build (or a helper that does)."""
import re
from pathlib import Path

WORKTREE = Path("/Users/edwardtan/git/solid-new/.worktrees/new/loadX")
OUT_DIR = Path("/private/tmp/claude-501/s/283008210176/scratchpad/agy/exactload1")

def collect_targets(crate: str):
    tests_dir = WORKTREE / "crates" / crate / "tests"
    targets = {}
    for entry in sorted(tests_dir.iterdir()):
        if entry.name in ("support", "common"):
            continue
        if entry.is_file() and entry.suffix == ".rs":
            targets[entry.stem] = [entry]
        elif entry.is_dir() and (entry / "main.rs").exists():
            targets[entry.name] = sorted(entry.rglob("*.rs"))
    return targets

def find_included_files(files: list[Path]) -> list[Path]:
    extra = []
    seen = set(f.resolve() for f in files)
    queue = list(files)
    while queue:
        f = queue.pop(0)
        txt = f.read_text()
        for m in re.finditer(r'#\[path\s*=\s*"([^"]+)"\]', txt):
            p = (f.parent / m.group(1)).resolve()
            if p.exists() and p not in seen:
                seen.add(p)
                extra.append(p)
                queue.append(p)
    return extra

def strip_comments(s: str) -> str:
    out = []
    for line in s.splitlines():
        in_str = False
        esc = False
        cut = len(line)
        i = 0
        while i < len(line):
            c = line[i]
            if in_str:
                if esc:
                    esc = False
                elif c == '\\':
                    esc = True
                elif c == '"':
                    in_str = False
            else:
                if c == '"':
                    in_str = True
                elif c == '/' and i + 1 < len(line) and line[i + 1] == '/':
                    cut = i
                    break
            i += 1
        out.append(line[:cut])
    return "\n".join(out)

def extract_items(path: Path):
    lines = path.read_text().splitlines()
    tests = []
    helpers = {}
    i = 0
    while i < len(lines):
        m = re.match(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)\s*(?:<[^>]*>)?\s*\(", lines[i])
        if m:
            fn_name = m.group(1)
            attr_start = i - 1
            is_test = False
            is_ignored = False
            while attr_start >= 0 and (lines[attr_start].strip().startswith("#[") or lines[attr_start].strip().startswith("//")):
                s = lines[attr_start].strip()
                if s == "#[test]":
                    is_test = True
                if s.startswith("#[ignore"):
                    is_ignored = True
                attr_start -= 1
            header_comments = "\n".join(lines[attr_start + 1 : i])
            depth = 0
            started = False
            k = i
            while k < len(lines):
                code = strip_comments(lines[k])
                code = re.sub(r'"(?:\\.|[^"\\])*"', '""', code)
                for ch in code:
                    if ch == '{':
                        depth += 1
                        started = True
                    elif ch == '}':
                        depth -= 1
                if started and depth <= 0:
                    break
                k += 1
            body = "\n".join(lines[i : k + 1])
            if is_test:
                tests.append((fn_name, i + 1, k + 1, is_ignored, body, header_comments))
            else:
                helpers[fn_name] = helpers.get(fn_name, "") + "\n" + body
            i = k + 1
        else:
            i += 1
    return tests, helpers

def asserts_exact_positive(code: str) -> bool:
    flat = re.sub(r'\s+', ' ', code)
    for m in re.finditer(r'assert!\s*\(', flat):
        start = m.end()
        depth = 1
        j = start
        while j < len(flat) and depth > 0:
            if flat[j] == '(': depth += 1
            elif flat[j] == ')': depth -= 1
            j += 1
        arg = flat[start : j - 1]
        cond = arg
        d = 0
        for idx, ch in enumerate(arg):
            if ch in '([{': d += 1
            elif ch in ')]}': d -= 1
            elif ch == ',' and d == 0:
                cond = arg[:idx]
                break
        if '.exact' in cond and not re.search(r'!\s*[a-zA-Z0-9_().&*\s]*\.exact\b', cond):
            return True
    for m in re.finditer(r'assert_(?:eq|ne)!\s*\(', flat):
        start = m.end()
        depth = 1
        j = start
        while j < len(flat) and depth > 0:
            if flat[j] == '(': depth += 1
            elif flat[j] == ')': depth -= 1
            j += 1
        arg = flat[start : j - 1]
        if 'the exact build timed out' in arg:
            return True
        if '.exact' in arg and 'true' in arg and '!mesh.exact' not in arg and 'false' not in arg:
            return True
    if re.search(r'\bif\s+![a-zA-Z0-9_().]+\.exact\b[^}]*(?:panic!|Err\(|failures\.push|bad\.push)', flat):
        return True
    if re.search(r'if\s+[a-zA-Z0-9_]+\.exact\s*\{\s*"exact"', flat):
        return True
    if re.search(r'\.exact\(\)\s*!=\s*[a-zA-Z0-9_]+\.exact\b', flat):
        return True
    return False

BUILD_RE = re.compile(r'\.build\s*\(|\.build_cancellable\s*\(')
WITHIN_RE = re.compile(r'\.build_within\s*\(')
DW_RE = re.compile(r'\bDisplayWorker\b')
COST_RE = re.compile(r'\bexact_cost\b')

def has_engine_build(code: str) -> bool:
    if not BUILD_RE.search(code):
        return False
    # Exclude mesh_only().build(...) and ExtrusionDraft::build (draft.build(&mut engine, ...))
    cleaned = re.sub(r'MeshEngine::mesh_only\(\)\s*\.build\s*\(', '', code)
    cleaned = re.sub(r'\bdraft\.build\s*\(', '', cleaned)
    return bool(BUILD_RE.search(cleaned))

def main():
    rows = []
    binaries = []

    for crate in ["model", "engine"]:
        pkg = f"solid-{crate}"
        for target_name, files in collect_targets(crate).items():
            # Skip many_holes: its only exact assertion is on DisplayWorker (final_body); engine.build is only used to pick the top face of a Box in plate_with_sketch().
            if (pkg, target_name) == ("solid-model", "many_holes"):
                continue

            support = find_included_files(files)
            helpers = {}
            file_tests = []
            for f in files:
                ts, hs = extract_items(f)
                for k, v in hs.items():
                    helpers[k] = helpers.get(k, "") + "\n" + v
                for t in ts:
                    file_tests.append((f, t))
            for f in support:
                _, hs = extract_items(f)
                for k, v in hs.items():
                    helpers[k] = helpers.get(k, "") + "\n" + v

            def calls_of(body: str):
                code = strip_comments(body)
                return set(re.findall(r'\b([A-Za-z0-9_]+)\s*\(', code))

            h_build = {h for h, b in helpers.items() if has_engine_build(strip_comments(b))}
            h_exact = {h for h, b in helpers.items() if asserts_exact_positive(strip_comments(b))}
            h_within = {h for h, b in helpers.items() if WITHIN_RE.search(strip_comments(b))}
            h_dw = {h for h, b in helpers.items() if DW_RE.search(strip_comments(b))}
            h_cost = {h for h, b in helpers.items() if COST_RE.search(strip_comments(b))}

            changed = True
            while changed:
                changed = False
                for h, b in helpers.items():
                    cs = calls_of(b)
                    for s in (h_build, h_exact, h_within, h_dw, h_cost):
                        if h not in s and (cs & s):
                            s.add(h); changed = True

            matched_in_bin = 0
            for f, (fn_name, start_l, end_l, is_ignored, body, comments) in file_tests:
                code = strip_comments(body)
                cs = calls_of(body)
                direct_exact = asserts_exact_positive(code)
                helper_exact = bool(cs & h_exact)
                uses_build = has_engine_build(code) or bool(cs & h_build)
                uses_within = bool(WITHIN_RE.search(code)) or bool(cs & h_within)
                uses_dw = bool(DW_RE.search(code)) or bool(cs & h_dw)
                uses_cost = bool(COST_RE.search(code)) or bool(cs & h_cost)

                if (direct_exact or helper_exact) and uses_build:
                    matched_in_bin += 1
                    rel = str(f.relative_to(WORKTREE))
                    rows.append((
                        pkg, target_name, rel, fn_name, str(start_l),
                        "1" if is_ignored else "0",
                        "1" if uses_within else "0",
                        "1" if uses_dw else "0",
                        "1" if uses_cost else "0",
                    ))

            if matched_in_bin > 0:
                binaries.append((pkg, target_name, matched_in_bin))

    with (OUT_DIR / "class_tests.tsv").open("w") as f:
        f.write("package\tbinary\tfile\ttest\tline\tignored\talso_within\talso_dw\talso_cost\n")
        for r in rows:
            f.write("\t".join(r) + "\n")

    with (OUT_DIR / "class_binaries.tsv").open("w") as f:
        f.write("package\tbinary\ttest_count\n")
        for r in binaries:
            f.write("\t".join(str(x) for x in r) + "\n")

    model_bins = [b for b in binaries if b[0] == "solid-model"]
    engine_bins = [b for b in binaries if b[0] == "solid-engine"]
    print(f"Total binaries in class: {len(binaries)} (solid-model: {len(model_bins)}, solid-engine: {len(engine_bins)})")
    print(f"Total tests in class: {len(rows)} (ignored: {sum(1 for r in rows if r[5] == '1')})")

if __name__ == "__main__":
    main()
