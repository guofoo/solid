//! step2, piece 3: the export's read-back check compares what it read. Each solid an export
//! writes is read back as an import would read it; before step2 the check refused only a solid
//! the importer refused, so a file that read back as another closed solid was written. Now the
//! count of solids, the volume and the area read back are held to the body's (1e-6 relative).
//! A writer made wrong on purpose (every point of the records moved out by 1%, a valid closed
//! solid 3% larger) is refused with the figures that differed; the right writer is not.
use solid_engine::*;

fn grown(rows: &mut [String]) {
    for row in rows.iter_mut() {
        let Some(rest) = row.strip_prefix("CARTESIAN_POINT('',(") else { continue };
        let numbers = rest.trim_end_matches("))");
        let moved: Vec<String> = numbers.split(',').map(|n| format!("{:.12}", n.parse::<f64>().unwrap() * 1.01)).collect();
        *row = format!("CARTESIAN_POINT('',({}))", moved.join(","));
    }
}

#[test]
fn a_file_that_reads_back_as_another_body_is_not_written() {
    let block = Solid::Box { size: [20., 12., 16.] };
    let mut right = StepFile::default();
    let (volume, _) = right.add("block", &block, [0.; 3], [0.; 3]).unwrap();
    assert!((volume - 3840.).abs() < 1e-9);
    let mut wrong = StepFile::deliberately_wrong(grown);
    let refused = wrong.add("block", &block, [0.; 3], [0.; 3]).unwrap_err().to_string();
    assert!(
        refused.contains("it read back from STEP as another body (3956.") && refused.contains("where the body measures 3840.000000 mm³). Nothing of it was written"),
        "{refused}"
    );
    assert_eq!(wrong.body_count(), 0);
    // What the wrong writer writes is a closed solid the reader takes: only the comparison
    // keeps it out. The right file, moved the same way, reads back 1.01³ as large.
    let text = String::from_utf8(right.finish().unwrap()).unwrap();
    let moved: Vec<String> = text
        .lines()
        .map(|line| match line.split_once('=') {
            Some((id, row)) if row.starts_with("CARTESIAN_POINT(") => {
                let mut rows = [row.trim_end_matches(';').to_owned()];
                grown(&mut rows);
                format!("{id}={};", rows[0])
            }
            _ => line.to_owned(),
        })
        .collect();
    let back = import_step(&moved.join("\n")).unwrap();
    let [(_, body)] = &back.bodies[..] else { panic!("{} bodies", back.bodies.len()) };
    assert!((body.volume() - 3840. * 1.01f64.powi(3)).abs() < 1e-6, "{}", body.volume());
}

#[test]
fn the_comparison_names_the_figure_that_differs() {
    let body = (1000., 600., 1);
    assert_eq!(read_back_differs(body, (1000.0005, 600.0003, 1)), None);
    assert_eq!(read_back_differs(body, (1000., 600., 2)).as_deref(), Some("2 solids where 1 were written"));
    assert_eq!(read_back_differs(body, (1000.01, 600., 1)).as_deref(), Some("1000.010000 mm³ where the body measures 1000.000000 mm³"));
    assert_eq!(read_back_differs(body, (1000., 600.01, 1)).as_deref(), Some("600.010000 mm² of surface where the body has 600.000000 mm²"));
}
