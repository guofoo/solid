import shlex, subprocess, sys

CMD_FILE = "/private/tmp/claude-501/s/283008210176/scratchpad/agy/chamferabout1/probes/cargo_cmd.txt"

def main():
    src = sys.argv[1]
    out = sys.argv[2]
    text = open(CMD_FILE).read().strip()
    start = text.index("`") + 1
    end = text.rindex("`")
    tokens = shlex.split(text[start:end])
    cmd = [tokens[0], "--edition=2021", "-C", "opt-level=3", "-C", "lto=off", "-C", "embed-bitcode=no", src, "-o", out]
    i = 0
    while i < len(tokens):
        if tokens[i] == "-L" and i + 1 < len(tokens):
            cmd.extend(["-L", tokens[i + 1]])
            i += 2
        elif tokens[i] == "--extern" and i + 1 < len(tokens):
            cmd.extend(["--extern", tokens[i + 1]])
            i += 2
        else:
            i += 1
    # Also expose makepad_csg_cad / makepad_csg_mesh / makepad_csg_graph / makepad_csg_math / makepad_csg_brep_model if needed
    for tok in tokens:
        if tok.startswith("dependency="):
            d = tok.split("=", 1)[1]
            for crate, lib in [
                ("makepad-csg-cad", "makepad_csg_cad"),
                ("makepad-csg-mesh", "makepad_csg_mesh"),
                ("makepad-csg-graph", "makepad_csg_graph"),
                ("makepad-csg-math", "makepad_csg_math"),
                ("makepad-csg-brep-model", "makepad_csg_brep_model"),
            ]:
                if f"/{crate}/" in d:
                    import glob, os
                    rlibs = glob.glob(os.path.join(d, f"lib{lib}-*.rlib"))
                    if rlibs:
                        cmd.extend(["--extern", f"{lib}={rlibs[0]}"])
    res = subprocess.run(cmd)
    sys.exit(res.returncode)

if __name__ == "__main__":
    main()
