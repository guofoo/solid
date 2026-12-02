use super::part21::*;

/// Resolve a length measure in its own unit, including conversion-based units (inches).
fn length(file: &File, id: Id, seen: &mut Vec<Id>) -> R<f64> {
    if seen.contains(&id) || seen.len() >= 16 {
        return Err("Cyclic STEP length units".into());
    }
    seen.push(id);
    let result = if let Ok(a) = file.fields(id, "SI_UNIT") {
        let prefix = match a.at(a.len().checked_sub(2).ok_or("incomplete SI unit")?)? {
            Value::Omitted => 1.,
            Value::Enum(s) => match s.as_str() {
                "MILLI" => 1e-3,
                "CENTI" => 1e-2,
                "DECI" => 0.1,
                "MICRO" => 1e-6,
                "KILO" => 1e3,
                _ => return Err(format!("Unsupported SI length prefix {s}")),
            },
            _ => return Err("Invalid SI prefix".into()),
        };
        if !matches!(a.last(),Some(Value::Enum(s)) if s=="METRE") {
            return Err("Expected a length in metres".into());
        }
        prefix * 1000.
    } else {
        let a = file.fields(id, "CONVERSION_BASED_UNIT")?;
        let factor = a.last().ok_or("missing length conversion factor")?.id()?;
        let measure = file
            .fields(factor, "MEASURE_WITH_UNIT")
            .or_else(|_| file.fields(factor, "LENGTH_MEASURE_WITH_UNIT"))?;
        value(measure.at(0)?)? * length(file, measure.at(1)?.id()?, seen)?
    };
    seen.pop();
    if result.is_finite() && result > 0. {
        Ok(result)
    } else {
        Err("Invalid STEP length scale".into())
    }
}
fn value(v: &Value) -> R<f64> {
    match v {
        Value::Typed(name, args)
            if name == "LENGTH_MEASURE" || name == "POSITIVE_LENGTH_MEASURE" =>
        {
            args.at(0)?.num()
        }
        _ => v.num(),
    }
}
fn angle(file: &File, id: Id, depth: usize) -> R<f64> {
    if depth > 16 {
        return Err("Cyclic STEP angle units".into());
    }
    if let Ok(a) = file.fields(id, "SI_UNIT") {
        return if matches!(a.last(),Some(Value::Enum(s)) if s=="RADIAN")
            && matches!(a.get(a.len().saturating_sub(2)), Some(Value::Omitted))
        {
            Ok(1.)
        } else {
            Err("Unsupported STEP plane-angle unit".into())
        };
    }
    let factor = file
        .fields(id, "CONVERSION_BASED_UNIT")?
        .last()
        .ok_or("missing angle conversion")?
        .id()?;
    let m = file
        .fields(factor, "MEASURE_WITH_UNIT")
        .or_else(|_| file.fields(factor, "PLANE_ANGLE_MEASURE_WITH_UNIT"))?;
    let n = match m.at(0)? {
        Value::Typed(name, vals)
            if name == "PLANE_ANGLE_MEASURE" || name == "POSITIVE_PLANE_ANGLE_MEASURE" =>
        {
            vals.at(0)?.num()?
        }
        v => v.num()?,
    };
    let rad = n * angle(file, m.at(1)?.id()?, depth + 1)?;
    if rad > 0. && rad.is_finite() {
        Ok(rad)
    } else {
        Err("Invalid angle conversion".into())
    }
}
pub(super) fn context(file: &File, ctx: Id) -> R<(f64, f64, f64)> {
    let units = file
        .fields(ctx, "GLOBAL_UNIT_ASSIGNED_CONTEXT")?
        .at(0)?
        .ids()?;
    let converted_measure = |id, kind: &str| {
        let Some(measure) = file
            .fields(id, "CONVERSION_BASED_UNIT")
            .ok()
            .and_then(|a| a.last()?.id().ok())
            .and_then(|id| file.row(id).ok())
        else {
            return false;
        };
        measure.iter().any(|(name, args)| {
            name == &format!("{kind}_WITH_UNIT")
                || matches!(args.first(),Some(Value::Typed(name,_)) if name==kind)
        })
    };
    let mut angles = units.iter().copied().filter(|&id| {
        file.has(id, "PLANE_ANGLE_UNIT")
            || converted_measure(id, "PLANE_ANGLE_MEASURE")
            || file
                .fields(id, "SI_UNIT")
                .is_ok_and(|a| matches!(a.last(),Some(Value::Enum(s)) if s=="RADIAN"))
    });
    let rad = angles
        .next()
        .map(|i| angle(file, i, 0))
        .transpose()?
        .unwrap_or(1.);
    if angles.next().is_some() {
        return Err("The representation has conflicting plane-angle units".into());
    }
    let mut lengths = units.into_iter().filter(|&u| {
        file.has(u, "LENGTH_UNIT")
            || converted_measure(u, "LENGTH_MEASURE")
            || file
                .fields(u, "SI_UNIT")
                .is_ok_and(|a| matches!(a.last(),Some(Value::Enum(s)) if s=="METRE"))
    });
    let mm = length(
        file,
        lengths
            .next()
            .ok_or("The representation has no length unit")?,
        &mut vec![],
    )?;
    if lengths.next().is_some() {
        return Err("The representation has conflicting length units".into());
    }
    let mut tol = None;
    if let Ok(c) = file.fields(ctx, "GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT") {
        for u in c.at(0)?.ids()? {
            let uncertainty = file.fields(u, "UNCERTAINTY_MEASURE_WITH_UNIT")?;
            let m = file.fields(u, "MEASURE_WITH_UNIT").unwrap_or(uncertainty);
            if let Value::Typed(name, _) = m.at(0)? {
                if !name.contains("LENGTH") {
                    continue;
                }
            }
            let uncertainty = value(m.at(0)?)? * length(file, m.at(1)?.id()?, &mut vec![])?;
            if !uncertainty.is_finite() || uncertainty <= 0. {
                return Err("Invalid STEP uncertainty".into());
            }
            tol = Some(tol.map_or(uncertainty, |t: f64| t.min(uncertainty)));
        }
    }
    Ok((mm, tol.unwrap_or(1e-5).min(1e-5), rad))
}
