"""Disable intersection candidates in the independently archived engine. Restore both original files before returning."""
from mw import *
import shutil
src=OUT/'mutant/src'; v='app/src/visit.rs'; shutil.copyfile(ROOT/v,src/v)
f='crates/engine/src/bindings.rs';c=(src/f).read_text();a='crate::combination::boxes_meet(*b, this_box, 1e-9)';assert c.count(a)==1
try:
    (src/f).write_text(c.replace(a,'{ let _ = (b, this_box); false }'))
    cmd=['cargo','test','--release','--offline','-p','solid-model','--test','hole_copies','--','--exact','copies_that_land_where_an_earlier_one_has_cut_remove_nothing_more_and_are_not_counted','every_place_a_repeated_hole_lands_under_every_repeater_and_depth_rule','--test-threads=1']
    r=subprocess.run(cmd,cwd=src,env=dict(os.environ,CARGO_BUILD_JOBS='6'));print('MUTANT EXIT',r.returncode)
finally: (src/f).write_text(c)

