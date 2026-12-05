from pathlib import Path
o=Path(__file__).resolve().parents[1]
gate=Path.cwd().parent/'gate'
# Compile the throwaway driver in scratch using the read-only prebuilt libraries of the gate binary.
import subprocess,sys,os
s=(o/'probes/link.py').read_text().replace("Path('target/release/build')","(gate/'target/release/build')")
sys.argv=['link',str(o/'probes/display.rs'),str(o/'main-display')]
os.chdir(o)
exec(s)
