from pathlib import Path
import subprocess as sp,os
r=Path(os.environ['REVIEW']); tree=r/'cuts'
tests=tree/'crates/model/tests'
text=(tests/'copykept.rs').read_text()
block=(tests/'refgone.rs').read_text()
more=block[block.index('struct Block {'):block.index('fn fillet_row(')]
rim=(tests/'round_part_dimensions.rs').read_text()
rim=rim[:rim.index('        if state == "old" {')]+'''        doc.rename_row(row,"Locating lugs").unwrap();
        super::output(&doc,"rim-before");assert!(doc.release(row));
        println!("RIM {}",doc.sketch_constraint_name(sketch,id).unwrap());
        super::output(&doc,"rim-after");
        break;
    }
}
}'''
rim=rim.replace('fn a_dimension_to_a_removed_copy_keeps_the_picked_rim','fn review_bp_extra_rim').replace('let mut faults = vec![];','').replace('#[path = "old_files/mod.rs"]\nmod old_files;','')
rim=rim[:rim.index('#[test]')]+rim[rim.index('fn two_holes()'):rim.index('#[test]\nfn the_far_rim')]+rim[rim.index('#[test]\nfn review_bp_extra_rim'):]
s=text+'\n'+more+'\n'+(r/'probe_model.rs').read_text()+'\nmod extra_rims {\n'+rim
p=tests/'bp_probe.rs';assert not p.exists()
try:
 p.write_text(s)
 sp.run(['bash','-c','. "$FIRST/review-run.sh"; review_run "$1" cargo test --release --offline -p solid-model --test bp_probe review_bp_extra -- --nocapture --test-threads=1','x',__import__('sys').argv[1]],cwd=tree,env=dict(os.environ,CARGO_TARGET_DIR=str(tree/'target')),check=True)
finally:
 assert p.read_text()==s
 p.rename(r/(__import__('sys').argv[1]+'.rs'))
