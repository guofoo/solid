"""Review R part 2, second pass: the same faults, with each sub-table of the table run even when an earlier one fails."""
import subprocess, sys, shutil, os, json
from pathlib import Path
from mutants import M, ROOT, SRC, BIN, env
T='crates/model/tests/hole_copies.rs'
def patched_table():
    code=(ROOT/T).read_text()
    for f in ['overlapping_rows_and_tangencies','every_place_a_repeated_hole_lands_under_every_repeater_and_depth_rule',
              'every_place_a_repeated_hole_on_a_flat_face_lands_under_every_repeater_and_depth_rule',
              'every_copy_on_its_seeds_face_of_a_plate_turned_by_a_hair_is_drilled_from_that_face',
              'copies_that_land_where_an_earlier_one_has_cut_remove_nothing_more_and_are_not_counted',
              'a_hole_on_an_inside_face_repeated_onto_the_opposite_face_cuts_there']:
        old=f'    cells += {f}();\n'; assert code.count(old)==1,f
        code=code.replace(old,f'    cells += std::panic::catch_unwind({f}).unwrap_or_else(|e| {{ let m = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(); wrong.push(format!("SUBTABLE {f}: {{}}", m.lines().take(4).collect::<Vec<_>>().join(" / "))); 0 }});\n')
    return code
for name in (sys.argv[1:] or [k for k in M if M[k][3]=='model']):
    f,old,new,which=M[name]
    shutil.copyfile(ROOT/f,SRC/f); code=(SRC/f).read_text(); assert code.count(old)==1; (SRC/f).write_text(code.replace(old,new))
    (SRC/T).write_text(patched_table())
    r=subprocess.run(['cargo','test','--release','--offline','--no-run','--message-format=json','-p','solid-model','--test','hole_copies'],cwd=SRC,env=env,capture_output=True,text=True)
    exe=[json.loads(l).get('executable') for l in r.stdout.splitlines() if l.startswith('{') and json.loads(l).get('executable')]
    print(name,'build exit',r.returncode,flush=True)
    if r.returncode: print(r.stderr[-2000:])
    else: shutil.copyfile(exe[-1],BIN/(name+'-table')); os.chmod(BIN/(name+'-table'),0o755)
    shutil.copyfile(ROOT/f,SRC/f); shutil.copyfile(ROOT/T,SRC/T)
