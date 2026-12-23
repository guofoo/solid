from pathlib import Path
p=Path(__file__).parent
def update(n,x,y):
 f=Path(n);t=f.read_text();assert x in t;f.write_text(t.replace(x,y))
update(p/'flare.rs','std::env::var("FLARE_TRIAL").as_deref()==Ok(name)','''let mode=std::env::var("FLARE_TRIAL");
    mode.as_deref()==Ok(name) || (mode.as_deref()==Ok("shared") && matches!(name,"E"|"T"|"D"))''')
update(p/'flare.rs','return length.max(section*length+e.volume/(size*size));','''let new_length = length.max(section*length+e.volume/(size*size));
            if new_length!=length && trial("shared"){ eprintln!("DIFF E"); }
            return new_length;''')
update(p/'edit.py','            if ends.reach[0] > 0.', '''            if ends.reach != [0.; 2] && crate::flare::trial("shared") { eprintln!("DIFF T"); }
            if ends.reach[0] > 0.''')
update(p/'edit.py','            end_charge[0] += dv;', '''            if (dv != 0. || da != 0.) && crate::flare::trial("shared") { eprintln!("DIFF D"); }
            end_charge[0] += dv;''')
update(p/'probe.rs','if group=="tracked"{','if group=="tracked" || group=="replay"{')
update(p/'probe.rs','p.join("tracked")','p.join(if group=="replay"{"replay"}else{"tracked"})')
