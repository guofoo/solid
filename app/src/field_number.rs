//! Numbers from editable fields, in the document's millimetres or degrees.
#[derive(Clone, Copy)]
pub(super) enum Quantity { Length, Angle, Count, Scalar }

#[derive(Debug, PartialEq, Eq)]
pub(super) enum NumberError<'a> {
    Syntax,
    Unit(&'a str),
    Dimension(Dimension, Dimension),
    UnlikeTerms,
    DivisionByZero,
    NotFinite,
    FractionalCount,
}

impl NumberError<'_> {
    pub(super) fn explain(&self, input: &str, fallback: impl FnOnce() -> String) -> String {
        let detail = match self {
            Self::Unit(unit) => format!("{unit} is not a unit"),
            Self::Dimension(actual, expected) => return format!("{} is {}, not {}", input.trim(), actual.name(), expected.name()),
            Self::UnlikeTerms => "cannot add or subtract quantities of different kinds".into(),
            Self::DivisionByZero => "cannot divide by zero".into(),
            Self::NotFinite => "the result is not finite".into(),
            Self::FractionalCount => return fallback(),
            Self::Syntax => return fallback(),
        };
        format!("'{}': {detail}", input.trim())
    }

    pub(super) fn message(&self, input: &str) -> String {
        self.explain(input, || format!("\"{}\" is not a number", input.trim()))
    }
}

// Exponents of millimetres and degrees. A suffix participates in arithmetic
// just like multiplication by one unit, including after parentheses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Dimension(i32, i32);

impl Dimension {
    fn name(self) -> &'static str {
        match self {
            Self(0, 0) => "a pure number",
            Self(1, 0) => "a length",
            Self(2, 0) => "an area",
            Self(3, 0) => "a volume",
            Self(0, 1) => "an angle",
            _ => "a compound quantity",
        }
    }
}

#[derive(Clone, Copy)]
struct Value {
    number: f64,
    // Bare terms use field units when added to a dimensioned term or committed.
    dimension: Option<Dimension>,
}

/// The start of an expression in a numeric field, including leading
/// whitespace, either decimal separator, unary signs and grouping.
pub(super) fn starts_value(c: char) -> bool {
    c.is_ascii_digit() || c.is_whitespace() || matches!(c, '.' | ',' | '-' | '+' | '(')
}

pub(super) fn read_value(text: &str, quantity: Quantity) -> Result<f64, NumberError<'_>> {
    let expected = match quantity {
        Quantity::Length => Dimension(1, 0),
        Quantity::Angle => Dimension(0, 1),
        Quantity::Count | Quantity::Scalar => Dimension(0, 0),
    };
    let mut reader = Reader { rest: text, expected };
    let value = reader.sum(0)?;
    if !reader.rest.trim().is_empty() { return Err(NumberError::Syntax); }
    if let Some(actual) = value.dimension {
        if actual != expected { return Err(NumberError::Dimension(actual, expected)); }
    }
    let value = value.number;
    if matches!(quantity, Quantity::Count) && value.fract() != 0. {
        return Err(NumberError::FractionalCount);
    }
    Ok(value)
}

/// Read two expressions separated by a comma or whitespace. Try whole expressions
/// on each side so spaces inside units, parentheses and sums remain usable.
pub(super) fn read_pair(text: &str, left: Quantity, right: Quantity, hint: &str) -> Result<[f64; 2], String> {
    let text = text.trim();
    let pair = |a: &str, b: &str| {
        if [a.trim(), b.trim()].iter().any(|part| part.starts_with(',') || part.ends_with(',')) {
            return Err(hint.to_owned());
        }
        let a = read_value(a, left).map_err(|e| e.explain(a, || hint.into()))?;
        let b = read_value(b, right).map_err(|e| e.explain(b, || hint.into()))?;
        Ok([a, b])
    };
    let mut error = hint.to_owned();
    if let Some((a, b)) = text.split_once(',').filter(|(_, b)| !b.contains(',')) {
        match pair(a, b) {
            Ok(values) => return Ok(values),
            Err(why) => error = why,
        }
    }
    for (i, _) in text.match_indices(char::is_whitespace) {
        if let Ok(values) = pair(&text[..i], &text[i..]) { return Ok(values); }
    }
    Err(error)
}

struct Reader<'a> {
    rest: &'a str,
    expected: Dimension,
}

impl<'a> Reader<'a> {
    fn peek(&mut self) -> Option<u8> {
        self.rest = self.rest.trim_start();
        self.rest.as_bytes().first().copied()
    }

    fn take(&mut self, byte: u8) -> bool {
        if self.peek() != Some(byte) { return false; }
        self.rest = &self.rest[1..];
        true
    }

    fn sum(&mut self, nesting: usize) -> Result<Value, NumberError<'a>> {
        let mut value = self.product(nesting)?;
        loop {
            let sign = if self.take(b'+') { 1. } else if self.take(b'-') { -1. } else { return Ok(value); };
            let rhs = self.product(nesting)?;
            if value.dimension != rhs.dimension
                && value.dimension.unwrap_or(self.expected) != rhs.dimension.unwrap_or(self.expected) {
                return Err(NumberError::UnlikeTerms);
            }
            value.dimension = value.dimension.or(rhs.dimension);
            value.number = finite(value.number + sign * rhs.number)?;
        }
    }

    fn product(&mut self, nesting: usize) -> Result<Value, NumberError<'a>> {
        let mut value = self.factor(nesting)?;
        loop {
            let divide = if self.take(b'*') { false } else if self.take(b'/') { true } else { return Ok(value); };
            let rhs = self.factor(nesting)?;
            if value.dimension.is_some() || rhs.dimension.is_some() {
                let Dimension(l, a) = value.dimension.unwrap_or(Dimension(0, 0));
                let Dimension(r, b) = rhs.dimension.unwrap_or(Dimension(0, 0));
                value.dimension = Some(if divide { Dimension(l-r, a-b) } else { Dimension(l+r, a+b) });
            }
            value.number = finite(if divide {
                if rhs.number == 0. { return Err(NumberError::DivisionByZero); }
                value.number / rhs.number
            } else { value.number * rhs.number })?;
        }
    }

    fn factor(&mut self, nesting: usize) -> Result<Value, NumberError<'a>> {
        let mut sign = 1.;
        loop {
            if self.take(b'-') { sign = -sign; }
            else if !self.take(b'+') { break; }
        }
        let mut value = if self.take(b'(') {
            if nesting == 64 { return Err(NumberError::Syntax); }
            let value = self.sum(nesting + 1)?;
            if !self.take(b')') { return Err(NumberError::Syntax); }
            value
        } else {
            Value { number: self.number()?, dimension: None }
        };
        let unit = self.rest.trim_start();
        let end = unit.bytes().take_while(u8::is_ascii_alphabetic).count();
        value.number *= sign;
        if end == 0 { return Ok(value); }
        self.rest = &unit[end..];
        let unit = &unit[..end];
        let (factor, kind) = match unit.to_ascii_lowercase().as_str() {
            "mm" => (1., Dimension(1, 0)),
            "cm" => (10., Dimension(1, 0)),
            "in" => (25.4, Dimension(1, 0)),
            "ft" => (304.8, Dimension(1, 0)),
            "deg" => (1., Dimension(0, 1)),
            "rad" => (1_f64.to_degrees(), Dimension(0, 1)),
            _ => return Err(NumberError::Unit(unit)),
        };
        let Dimension(l, a) = value.dimension.unwrap_or(Dimension(0, 0));
        value.dimension = Some(Dimension(l + kind.0, a + kind.1));
        value.number = finite(value.number * factor)?;
        Ok(value)
    }

    fn number(&mut self) -> Result<f64, NumberError<'a>> {
        let text = self.rest;
        let end = text.bytes().take_while(|b| b.is_ascii_digit() || matches!(b, b'.' | b',')).count();
        let mut number_end = end;
        if matches!(text.as_bytes().get(end), Some(b'e' | b'E')) {
            let exponent = end + 1;
            let digits = exponent + usize::from(matches!(text.as_bytes().get(exponent), Some(b'+' | b'-')));
            let len = text[digits..].bytes().take_while(u8::is_ascii_digit).count();
            if len != 0 { number_end = digits + len; }
        }
        let number = &text[..number_end];
        self.rest = &text[number_end..];
        let value = if number.contains(',') { number.replace(',', ".").parse() } else { number.parse() };
        finite(value.map_err(|_| NumberError::Syntax)?)
    }
}

fn finite(value: f64) -> Result<f64, NumberError<'static>> {
    if value.is_finite() { Ok(value) } else { Err(NumberError::NotFinite) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn length_fields_evaluate_units_precedence_grouping_and_old_number_spellings() {
        for (input, expected) in [
            ("12mm", 12.), ("1.2cm", 12.), ("0.5in", 12.7), ("1 in", 25.4), ("2ft", 609.6),
            ("3+4", 7.), ("60/2", 30.), ("2*(3+4)", 14.), ("1in+2mm", 27.4),
            (" 12.5 ", 12.5), ("12,5", 12.5), ("-3", -3.), ("4-3*2", -2.),
            ("-(-10MM + 3) + 4e-1", 7.4), ("(1 + .5)cm", 15.), ("1in / 2", 12.7),
        ] {
            assert!((read_value(input, Quantity::Length).unwrap() - expected).abs() < 1e-10, "{input}");
        }
    }

    #[test]
    fn angles_convert_to_degrees_and_counts_accept_only_unitless_whole_results() {
        use Quantity::*;
        assert_eq!(read_value("90deg", Angle), Ok(90.));
        assert_eq!(read_value("1.5708rad + 90", Angle), Ok(1.5708_f64.to_degrees() + 90.));
        assert_eq!(read_value("-90", Angle), Ok(-90.));
        assert_eq!(read_value("2*(2+1)", Count), Ok(6.));
        assert_eq!(read_value("2/3", Count), Err(NumberError::FractionalCount));
        assert_eq!(read_value("2mm", Count), Err(NumberError::Dimension(Dimension(1, 0), Dimension(0, 0))));
        assert_eq!(read_value("1in", Angle), Err(NumberError::Dimension(Dimension(1, 0), Dimension(0, 1))));
        assert_eq!(read_value("90deg", Length), Err(NumberError::Dimension(Dimension(0, 1), Dimension(1, 0))));
    }

    #[test]
    fn dimensions_follow_products_quotients_and_suffixes() {
        for input in ["(1in)in", "2in*3in", "(-2cm)*3ft"] {
            assert!(read_value(input, Quantity::Length).unwrap_err().message(input).contains("is an area, not a length"));
        }
        for (input, expected) in [("2*3in", 152.4), ("3in/2", 38.1), ("(1in+2mm)*2", 54.8)] {
            assert!((read_value(input, Quantity::Length).unwrap() - expected).abs() < 1e-10);
        }
        assert_eq!(read_value("2cm/5mm", Quantity::Count), Ok(4.));
        assert!(read_value("(1rad)deg", Quantity::Angle).is_err());
        assert!(read_value("1in+2deg", Quantity::Length).is_err());
    }

    #[test]
    fn malformed_values_and_nonfinite_results_are_refused_with_a_reason() {
        use Quantity::Length;
        for text in ["", "abc", "inf", "1+", "(2+4", "2 4", "1e-", "2.5.4", "1mm2"] {
            assert!(read_value(text, Length).is_err(), "{text}");
        }
        assert_eq!(read_value("12mn", Length).unwrap_err().message("12mn"), "'12mn': mn is not a unit");
        assert_eq!(read_value("2/(1-1)", Length), Err(NumberError::DivisionByZero));
        assert_eq!(read_value("1e309", Length), Err(NumberError::NotFinite));
        assert!(read_value(&format!("{}1{}", "(".repeat(100), ")".repeat(100)), Length).is_err());
    }
}
