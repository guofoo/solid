from pathlib import Path
import os,textwrap
base=Path('crates/model/tests/chamfer_weld')
p=base/'contact.rs'
t=p.read_text()
i=t.index('            let mut d = Document::new();',t.index('        for bore in [false, true] {'))
j=t.index('            table.row(',i)
k=t.index('// Integrate the crossing',j)
a=t[i:j]
t=t[:i]+'''            let (d,c,f)=dip(bore,gap);
            table.row(format!("dip{bore} {gap}"),d,c,f);
        }
    }
}
pub(super) fn dip(bore:bool,gap:f64)->(Document,ItemId,Figures){
    let s=2.+gap;
'''+textwrap.indent(textwrap.dedent(a),'    ')+'''    (d,c,Figures{v,a:area,c:[15.,(st.v*st.c[1]-my)/v,(st.v*10.-mz)/v]})
}
'''+t[k:]
i=t.index('        let mut d = Document::new();',t.index('fn rims(table'))
j=t.index('        table.row(',i)
k=t.index('#[test]',j)
t=t[:i]+'''        let (d,ch,f)=rim(gap);
        table.row(format!("rim {gap}"),d,ch,f);
    }
}
pub(super) fn rim(gap:f64)->(Document,ItemId,Figures){
'''+textwrap.indent(textwrap.dedent(t[i:j]),'    ')+'''    (d,ch,crossed(s))
}
'''+t[k:]
p.write_text(t)
