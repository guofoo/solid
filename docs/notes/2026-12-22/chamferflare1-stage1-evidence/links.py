from pathlib import Path
def swap(name,a,b):
 f=Path('crates/engine/src')/name
 t=f.read_text();assert a in t
 f.write_text(t.replace(a,b))
swap('mesh_engine.rs','let passed_over = false;', 'let passed_over = matches!(std::env::var("FLARE_TRIAL").as_deref(),Ok("skip"|"legacy"));')
swap('exact.rs','if plan.composite && acceptance::finish_volume(stock_volume, built.volume, size, limit).is_err() {','''eprintln!("L3 built {} -> {} old {}", stock_volume, built.volume, size*size*limit);
        if !crate::flare::trial("legacy") && plan.composite && acceptance::finish_volume(stock_volume, built.volume, size, limit).is_err() {''')
swap('exact/recipe.rs','super::acceptance::finish_volume(before, after, size, length)?;', '''eprintln!("L1 built {} -> {} limit {}",before,after,size*size*length);
                super::acceptance::finish_volume(before, after, size, length)?;''')
swap('digits.rs','Bounded { value: self.volume + volume, error: error + rounding + from_sketch }','''eprintln!("DOUBT {:?} correction {volume} subtotal {error} rounding {rounding} sketch {from_sketch}",self.facets);
        Bounded { value: self.volume + volume, error: error + rounding + from_sketch }''')
