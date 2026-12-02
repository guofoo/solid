//! Mark fields as the document reader consumes them. An unknown object is one
//! field, regardless of how many private fields its own format puts inside it.
use makepad_strict_json::Value as Json;
use std::cell::Cell;

pub(super) enum Value {
    Obj(Vec<(String, Cell<bool>, Value)>),
    Arr(Vec<Value>),
    Scalar(Json),
}

impl From<Json> for Value {
    fn from(json: Json) -> Self {
        match json {
            Json::Obj(fields) => Self::Obj(
                fields
                    .into_iter()
                    .map(|(key, v)| (key, Cell::new(false), v.into()))
                    .collect(),
            ),
            Json::Arr(values) => Self::Arr(values.into_iter().map(Value::from).collect()),
            other => Self::Scalar(other),
        }
    }
}

impl Value {
    pub fn get(&self, name: &str) -> Option<&Self> {
        self.get_if(name, |_| true)
    }
    /// An earlier format may represent the modern default but no other value.
    pub fn get_if(&self, name: &str, recognized: impl FnOnce(&Self) -> bool) -> Option<&Self> {
        let Self::Obj(fields) = self else { return None };
        let (_, seen, v) = fields.iter().find(|(key, _, _)| key == name)?;
        if !recognized(v) {
            return None;
        }
        seen.set(true);
        Some(v)
    }
    pub fn as_arr(&self) -> Option<&[Self]> {
        match self {
            Self::Arr(xs) => Some(xs),
            _ => None,
        }
    }
    pub fn scalar(&self) -> Option<&Json> {
        match self {
            Self::Scalar(v) => Some(v),
            _ => None,
        }
    }
    pub fn as_u64(&self) -> Option<u64> {
        self.scalar()?.as_u64()
    }
    pub fn as_str(&self) -> Option<&str> {
        self.scalar()?.as_str()
    }
    pub fn as_bool(&self) -> Option<bool> {
        self.scalar()?.as_bool()
    }
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Scalar(Json::Null))
    }

    pub fn unknown_fields(&self) -> Option<String> {
        fn visit(v: &Value, root: bool, count: &mut usize, examples: &mut Vec<String>) {
            match v {
                Value::Obj(fields) => {
                    for (key, seen, value) in fields {
                        if root && key == "pattern_previews" {
                            continue;
                        }
                        if seen.get() {
                            visit(value, false, count, examples);
                        } else {
                            *count += 1;
                            if examples.len() < 3 {
                                let mut chars = key.chars();
                                let mut name: String = chars
                                    .by_ref()
                                    .take(40)
                                    .map(|c| if c.is_control() { ' ' } else { c })
                                    .collect();
                                if chars.next().is_some() {
                                    name.push('…');
                                }
                                examples.push(name);
                            }
                        }
                    }
                }
                Value::Arr(values) => {
                    for value in values {
                        visit(value, false, count, examples);
                    }
                }
                Value::Scalar(_) => {}
            }
        }
        let mut count = 0;
        let mut names = Vec::new();
        visit(self, true, &mut count, &mut names);
        let fields = if count == 1 { "field" } else { "fields" };
        let pronoun = if count == 1 { "it" } else { "them" };
        (count > 0).then(|| {
            format!(
                "{count} unrecognised {fields} ({}). Save will not keep {pronoun}",
                names.join(", ")
            )
        })
    }
}
