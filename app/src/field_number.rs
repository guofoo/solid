//! Numbers from editable fields, in the document's millimetres or degrees.
#[derive(Clone, Copy)]
pub(super) enum Quantity { Length, Angle, Count, Scalar }

#[derive(Debug, PartialEq, Eq)]
pub(super) enum NumberError<'a> {
    Syntax,
    Unit(&'a str),
    WrongUnit(&'a str),
    DivisionByZero,
    NotFinite,
    FractionalCount,
}

impl NumberError<'_> {
    pub(super) fn explain(&self, input: &str, fallback: impl FnOnce() -> String) -> String {
        let detail = match self {
            Self::Unit(unit) => format!("{unit} is not a unit"),
            Self::WrongUnit(unit) => format!("{unit} is not a unit for this field"),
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

pub(super) fn read_value(text: &str, quantity: Quantity) -> Result<f64, NumberError<'_>> {
    let mut reader = Reader { rest: text, quantity };
    let value = reader.sum(0)?;
    if !reader.rest.trim().is_empty() { return Err(NumberError::Syntax); }
    if matches!(quantity, Quantity::Count) && value.fract() != 0. {
        return Err(NumberError::FractionalCount);
    }
    Ok(value)
}

struct Reader<'a> {
    rest: &'a str,
    quantity: Quantity,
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

    fn sum(&mut self, nesting: usize) -> Result<f64, NumberError<'a>> {
        let mut value = self.product(nesting)?;
        loop {
            value = if self.take(b'+') {
                value + self.product(nesting)?
            } else if self.take(b'-') {
                value - self.product(nesting)?
            } else {
                return finite(value);
            };
        }
    }

    fn product(&mut self, nesting: usize) -> Result<f64, NumberError<'a>> {
        let mut value = self.factor(nesting)?;
        loop {
            value = if self.take(b'*') {
                value * self.factor(nesting)?
            } else if self.take(b'/') {
                let divisor = self.factor(nesting)?;
                if divisor == 0. { return Err(NumberError::DivisionByZero); }
                value / divisor
            } else {
                return finite(value);
            };
        }
    }

    fn factor(&mut self, nesting: usize) -> Result<f64, NumberError<'a>> {
        let mut sign = 1.;
        loop {
            if self.take(b'-') { sign = -sign; }
            else if !self.take(b'+') { break; }
        }
        let value = if self.take(b'(') {
            if nesting == 64 { return Err(NumberError::Syntax); }
            let value = self.sum(nesting + 1)?;
            if !self.take(b')') { return Err(NumberError::Syntax); }
            value
        } else {
            self.number()?
        };
        let unit = self.rest.trim_start();
        let end = unit.bytes().take_while(u8::is_ascii_alphabetic).count();
        if end == 0 { return finite(sign * value); }
        self.rest = &unit[end..];
        let unit = &unit[..end];
        let (factor, kind) = match unit.to_ascii_lowercase().as_str() {
            "mm" => (1., Quantity::Length),
            "cm" => (10., Quantity::Length),
            "in" => (25.4, Quantity::Length),
            "ft" => (304.8, Quantity::Length),
            "deg" => (1., Quantity::Angle),
            "rad" => (1_f64.to_degrees(), Quantity::Angle),
            _ => return Err(NumberError::Unit(unit)),
        };
        match (self.quantity, kind) {
            (Quantity::Length, Quantity::Length) | (Quantity::Angle, Quantity::Angle) => finite(sign * value * factor),
            _ => Err(NumberError::WrongUnit(unit)),
        }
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
        assert_eq!(read_value("2mm", Count), Err(NumberError::WrongUnit("mm")));
        assert_eq!(read_value("1in", Angle), Err(NumberError::WrongUnit("in")));
        assert_eq!(read_value("90deg", Length), Err(NumberError::WrongUnit("deg")));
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
