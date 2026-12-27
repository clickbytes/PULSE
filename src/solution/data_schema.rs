//! Read-only projection of O35 descriptors from the same captured bytes as the data.
use super::{digest, manifest::safe, source::Readout, Manifest, Role};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

const SUFFIX: &str = ".data.json";
const DIAGNOSTIC_LIMIT: usize = 100;

#[derive(Debug, Default, Serialize)]
pub struct DeclaredData {
    pub descriptor_path: String,
    pub title: String,
    pub format: String,
    pub fields: Vec<DataField>,
    pub shape: DataShape,
    pub rows: Vec<Vec<String>>,
    pub diagnostics: Vec<DataDiagnostic>,
    pub usable: bool,
    pub decimal_char: char,
    pub missing_values: Vec<String>,
}

impl DeclaredData {
    pub fn number(&self, cell: &str) -> Option<f64> {
        if self.missing_values.iter().any(|value| value == cell) {
            return None;
        }
        parse_number(cell, self.decimal_char)
    }

    fn issue(&mut self, row: Option<usize>, column: Option<&str>, message: impl Into<String>) {
        if self.diagnostics.len() < DIAGNOSTIC_LIMIT {
            self.diagnostics.push(DataDiagnostic {
                row,
                column: column.map(str::to_owned),
                message: message.into(),
            });
        } else if self.diagnostics.len() == DIAGNOSTIC_LIMIT {
            self.diagnostics.push(DataDiagnostic {
                row: None,
                column: None,
                message: "Additional diagnostics omitted".into(),
            });
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DataField {
    pub name: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub unit: Option<String>,
    pub title: Option<String>,
    #[serde(default)]
    constraints: Constraints,
}

impl DataField {
    /// Whether the description says that every row must give this column a value.
    pub fn required(&self) -> bool {
        self.constraints.required
    }
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct Constraints {
    #[serde(default)]
    required: bool,
    #[serde(default, rename = "enum")]
    allowed: Vec<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DataShape {
    pub kind: String,
    pub x: Option<String>,
    #[serde(default, deserialize_with = "one_or_many")]
    pub y: Vec<String>,
    pub group: Option<String>,
    #[serde(alias = "z")]
    pub value: Option<String>,
    pub uncertainty: Option<String>,
}

impl Default for DataShape {
    fn default() -> Self {
        Self {
            kind: "table".into(),
            x: None,
            y: Vec::new(),
            group: None,
            value: None,
            uncertainty: None,
        }
    }
}

fn one_or_many<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Columns {
        One(String),
        Many(Vec<String>),
    }
    Ok(match Columns::deserialize(d)? {
        Columns::One(name) => vec![name],
        Columns::Many(names) => names,
    })
}

#[derive(Debug, Serialize)]
pub struct DataDiagnostic {
    /// CSV record number, including the header at 1.
    pub row: Option<usize>,
    pub column: Option<String>,
    pub message: String,
}

#[derive(Deserialize)]
struct Descriptor {
    pulse: String,
    name: String,
    title: Option<String>,
    path: String,
    format: String,
    hash: Option<String>,
    schema: TableSchema,
    #[serde(default)]
    shape: DataShape,
    #[serde(default)]
    dialect: Dialect,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Dialect {
    delimiter: Option<char>,
    decimal_char: Option<char>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TableSchema {
    fields: Vec<DataField>,
    #[serde(default = "missing_default")]
    missing_values: Vec<String>,
}

fn missing_default() -> Vec<String> {
    vec![String::new()]
}

fn data_scope(m: &Manifest, repo: &str, path: &str) -> bool {
    m.uses(repo)
        .any(|(_, binding)| binding.role == Role::Data && binding.relative(path).is_some())
}

pub(super) fn sidecar(m: &Manifest, repo: &str, path: &str) -> bool {
    path.ends_with(SUFFIX) && data_scope(m, repo, path)
}

fn adjacent_path(descriptor: &str, target: &str) -> Option<String> {
    if !safe(target) || target.contains('/') || target.ends_with(SUFFIX) {
        return None;
    }
    let (parent, name) = descriptor.rsplit_once('/').unwrap_or(("", descriptor));
    let base = name.strip_suffix(SUFFIX)?;
    let stem = target
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(target);
    if base != target && base != stem {
        return None;
    }
    Some(if parent.is_empty() {
        target.to_owned()
    } else {
        format!("{parent}/{target}")
    })
}

pub(super) fn additional_previews(m: &Manifest, repo: &str, out: &Readout) -> BTreeSet<String> {
    out.text
        .iter()
        .filter_map(|(path, text)| {
            if !sidecar(m, repo, path) {
                return None;
            }
            let desc: Descriptor =
                serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
            if desc.pulse != "data-v1" || desc.format != "csv" {
                return None;
            }
            let target = adjacent_path(path, &desc.path)?;
            (data_scope(m, repo, &target)
                && out.files.contains_key(&target)
                && !out.text.contains_key(&target))
            .then_some(target)
        })
        .collect()
}

pub(super) fn project(m: &Manifest, repo: &str, out: &Readout) -> BTreeMap<String, DeclaredData> {
    let mut result = BTreeMap::<String, DeclaredData>::new();
    for path in out.files.keys().filter(|path| sidecar(m, repo, path)) {
        let (target, mut data) = read(m, repo, out, path);
        let key = format!("{repo}/{target}");
        if let Some(first) = result.get_mut(&key) {
            let message = format!("More than one descriptor declares {target}");
            first.issue(None, None, &message);
            first.usable = false;
            data.issue(None, None, message);
            data.usable = false;
            result.insert(format!("{repo}/{path}"), data);
        } else {
            result.insert(key, data);
        }
    }
    result
}

fn read(m: &Manifest, repo: &str, out: &Readout, path: &str) -> (String, DeclaredData) {
    let mut data = DeclaredData {
        descriptor_path: path.into(),
        title: path.into(),
        decimal_char: '.',
        ..Default::default()
    };
    let Some(text) = out.text.get(path) else {
        data.issue(None, None, "Descriptor unavailable as captured UTF-8 text");
        return (path.into(), data);
    };
    let desc: Descriptor = match serde_json::from_str(text.trim_start_matches('\u{feff}')) {
        Ok(desc) => desc,
        Err(error) => {
            data.issue(None, None, format!("Invalid descriptor: {error}"));
            return (path.into(), data);
        }
    };
    data.title = desc.title.unwrap_or(desc.name);
    data.format = desc.format;
    data.fields = desc.schema.fields;
    data.shape = desc.shape;
    data.decimal_char = desc.dialect.decimal_char.unwrap_or('.');
    data.missing_values = desc.schema.missing_values;
    let Some(target) = adjacent_path(path, &desc.path).filter(|target| data_scope(m, repo, target))
    else {
        data.issue(
            None,
            None,
            "Descriptor must name its adjacent data file within the mounted data scope",
        );
        return (path.into(), data);
    };
    if desc.pulse != "data-v1" {
        data.issue(
            None,
            None,
            format!("Unsupported descriptor version: {}", desc.pulse),
        );
        return (target, data);
    }
    validate_schema(&mut data);
    if data.format != "csv" {
        data.issue(
            None,
            None,
            format!("Unsupported data format: {}", data.format),
        );
        return (target, data);
    }
    let Some(text) = out.text.get(&target) else {
        data.issue(None, None, "Data file unavailable as captured UTF-8 text");
        return (target, data);
    };
    if let Some(hash) = desc.hash {
        let expected = hash.strip_prefix("sha256:").unwrap_or(&hash);
        if expected != digest(text.as_bytes()) {
            data.issue(None, None, "Data file does not match the declared SHA-256");
        }
    }
    let delimiter = desc.dialect.delimiter.unwrap_or(',');
    if !matches!(delimiter, ',' | ';' | '\t')
        || !matches!(data.decimal_char, '.' | ',')
        || delimiter == data.decimal_char
    {
        data.issue(None, None, "Unsupported delimiter or decimal character");
        return (target, data);
    }
    match csv_records(text, delimiter) {
        Ok(rows) => validate_rows(&mut data, rows),
        Err((row, message)) => data.issue(Some(row), None, message),
    }
    data.usable = data.diagnostics.is_empty();
    (target, data)
}

fn validate_schema(data: &mut DeclaredData) {
    let columns = data
        .fields
        .iter()
        .map(|field| (field.name.clone(), field.kind.clone()))
        .collect::<BTreeMap<_, _>>();
    if columns.is_empty() || columns.len() != data.fields.len() || columns.contains_key("") {
        data.issue(
            None,
            None,
            "Schema must declare nonempty, unique column names",
        );
    }
    let issues = data
        .fields
        .iter()
        .filter_map(|field| {
            if !matches!(
                field.kind.as_str(),
                "string" | "number" | "integer" | "boolean" | "any"
            ) {
                return Some((
                    field.name.clone(),
                    format!("Unsupported column type: {}", field.kind),
                ));
            }
            field
                .unit
                .as_ref()
                .filter(|unit| unit.trim().is_empty() || unit.chars().any(char::is_control))
                .map(|_| (field.name.clone(), "Invalid declared unit".into()))
        })
        .collect::<Vec<_>>();
    for (column, message) in issues {
        data.issue(None, Some(&column), message);
    }
    let shape = &data.shape;
    let mut numeric = Vec::<String>::new();
    let incomplete = match shape.kind.as_str() {
        "series" => shape.x.is_none() || shape.y.is_empty(),
        "grid" => shape.x.is_none() || shape.y.len() != 1 || shape.value.is_none(),
        "values" => shape.value.is_none() && shape.y.is_empty(),
        _ => false,
    };
    if matches!(shape.kind.as_str(), "grid" | "series" | "values") {
        numeric.extend(
            shape
                .x
                .iter()
                .chain(&shape.y)
                .chain(shape.value.iter())
                .chain(shape.uncertainty.iter())
                .cloned(),
        );
    }
    let group = shape.group.clone();
    if incomplete {
        data.issue(None, None, "Shape is missing a required column reference");
    }
    for field in numeric {
        match columns.get(&field).map(String::as_str) {
            Some("number" | "integer") => {}
            Some(_) => data.issue(None, Some(&field), "Shape requires a numeric column here"),
            None => data.issue(None, Some(&field), "Shape references an undeclared column"),
        }
    }
    if let Some(group) = group.filter(|group| !columns.contains_key(group)) {
        data.issue(
            None,
            Some(&group),
            "Shape references an undeclared group column",
        );
    }
}

fn parse_number(value: &str, decimal: char) -> Option<f64> {
    let value = if decimal == ',' {
        if value.contains('.') {
            return None;
        }
        value.replace(',', ".").parse::<f64>().ok()
    } else {
        value.parse::<f64>().ok()
    };
    value.filter(|value| value.is_finite())
}

fn allowed_value(field: &DataField, value: &str, decimal: char) -> bool {
    field.constraints.allowed.is_empty()
        || field
            .constraints
            .allowed
            .iter()
            .any(|allowed| match field.kind.as_str() {
                "integer" => value
                    .parse::<i64>()
                    .ok()
                    .zip(allowed.as_i64())
                    .is_some_and(|(a, b)| a == b),
                "number" => parse_number(value, decimal)
                    .zip(allowed.as_f64())
                    .is_some_and(|(a, b)| a == b),
                "boolean" => value
                    .parse::<bool>()
                    .ok()
                    .zip(allowed.as_bool())
                    .is_some_and(|(a, b)| a == b),
                _ => allowed.as_str() == Some(value),
            })
}

fn validate_rows(data: &mut DeclaredData, mut records: Vec<Vec<String>>) {
    if records.is_empty() {
        data.issue(Some(1), None, "CSV has no header");
        return;
    }
    let header = records.remove(0);
    let expected = data
        .fields
        .iter()
        .map(|field| field.name.clone())
        .collect::<BTreeSet<_>>();
    let mut indices = BTreeMap::new();
    let mut repeated = false;
    for (index, column) in header.iter().enumerate() {
        if !expected.contains(column) {
            data.issue(Some(1), Some(column), "CSV column is not declared");
        }
        if indices.insert(column, index).is_some() {
            repeated = true;
            data.issue(Some(1), Some(column), "CSV header repeats a column");
        }
    }
    let order = data
        .fields
        .iter()
        .map(|field| indices.get(&field.name).copied())
        .collect::<Vec<_>>();
    for field in &expected {
        if !indices.contains_key(field) {
            data.issue(Some(1), Some(field), "Declared column is missing from CSV");
        }
    }
    if repeated || expected.len() != data.fields.len() {
        return;
    }
    let Some(order) = order.into_iter().collect::<Option<Vec<_>>>() else {
        return;
    };
    for (offset, row) in records.into_iter().enumerate() {
        let line = offset + 2;
        if row.len() != header.len() {
            data.issue(
                Some(line),
                None,
                format!("Expected {} fields, found {}", header.len(), row.len()),
            );
            continue;
        }
        let mut row = row.into_iter().map(Some).collect::<Vec<_>>();
        let mut cells = Vec::with_capacity(order.len());
        for (i, &column) in order.iter().enumerate() {
            let value = row[column].take().unwrap_or_default();
            let field = &data.fields[i];
            let missing = data.missing_values.contains(&value);
            let typed = missing
                || match field.kind.as_str() {
                    "number" => parse_number(&value, data.decimal_char).is_some(),
                    "integer" => value.parse::<i64>().is_ok(),
                    "boolean" => value.parse::<bool>().is_ok(),
                    _ => true,
                };
            let issue = if missing && field.constraints.required {
                Some("Required value is missing")
            } else if !typed {
                Some("Value does not match the declared type")
            } else if !missing && !allowed_value(field, &value, data.decimal_char) {
                Some("Value is outside the declared enum")
            } else {
                None
            };
            if let Some(issue) = issue {
                let name = field.name.clone();
                data.issue(Some(line), Some(&name), issue);
            }
            cells.push(value);
        }
        data.rows.push(cells);
    }
}

fn csv_records(text: &str, delimiter: char) -> Result<Vec<Vec<String>>, (usize, &'static str)> {
    const CELL_LIMIT: usize = 250_000;
    let mut input = text.trim_start_matches('\u{feff}').chars().peekable();
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut cells = 0;
    let mut quoted = false;
    let mut closed = false;
    while let Some(c) = input.next() {
        if quoted {
            if c != '"' {
                field.push(c);
            } else if input.next_if_eq(&'"').is_some() {
                field.push('"');
            } else {
                quoted = false;
                closed = true;
            }
        } else if c == delimiter || matches!(c, '\r' | '\n') {
            if c == '\r' {
                input.next_if_eq(&'\n');
            }
            cells += 1;
            if cells > CELL_LIMIT {
                return Err((records.len() + 1, "CSV exceeds the preview cell limit"));
            }
            record.push(std::mem::take(&mut field));
            closed = false;
            if c != delimiter {
                records.push(std::mem::take(&mut record));
            }
        } else if closed {
            return Err((
                records.len() + 1,
                "Unexpected character after a quoted CSV field",
            ));
        } else if c == '"' {
            if !field.is_empty() {
                return Err((
                    records.len() + 1,
                    "Unexpected quote in an unquoted CSV field",
                ));
            }
            quoted = true;
        } else {
            field.push(c);
        }
    }
    if quoted {
        return Err((records.len() + 1, "Unterminated quoted CSV field"));
    }
    if !record.is_empty() || !field.is_empty() || closed {
        if cells == CELL_LIMIT {
            return Err((records.len() + 1, "CSV exceeds the preview cell limit"));
        }
        record.push(field);
        records.push(record);
    }
    Ok(records)
}
