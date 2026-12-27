//! JSON for people: indented names and values, with lists of records as tables.

use serde_json::Value;

fn plain(v: &Value) -> Option<String> {
    match v {
        Value::Null => Some("-".into()),
        Value::String(s) => Some(s.clone()),
        // Sentences get a line each.
        Value::Array(a) if a.iter().any(|x| x.as_str().is_some_and(|s| s.ends_with('.'))) => None,
        Value::Array(a) => a.iter().map(plain).collect::<Option<Vec<_>>>().map(|v| v.join(", ")),
        Value::Object(o) => match (o.len(), o.get("value"), o.get("unit")) {
            (2, Some(v), Some(u)) => plain(v).zip(plain(u)).map(|(v, u)| format!("{v} {u}")),
            _ => None,
        },
        v => Some(v.to_string()),
    }
}

fn table(rows: &[Value]) -> Option<String> {
    let first = rows.first()?.as_object()?;
    let mut keys: Vec<&String> = first.keys().collect();
    for r in rows {
        keys.extend(r.as_object()?.keys().filter(|k| !keys.contains(k)).collect::<Vec<_>>());
    }
    let mut grid = vec![keys.iter().map(|k| k.to_string()).collect::<Vec<_>>()];
    for r in rows {
        grid.push(keys.iter().map(|k| r.get(k.as_str()).map_or(Some(String::new()), plain)).collect::<Option<_>>()?);
    }
    let width = |c: usize| grid.iter().map(|r| r[c].chars().count()).max().unwrap_or(0);
    let widths: Vec<usize> = (0..keys.len()).map(width).collect();
    let line = |r: &Vec<String>| r.iter().zip(&widths).map(|(t, w)| format!("{t:<w$}")).collect::<Vec<_>>().join("  ").trim_end().to_string();
    Some(grid.iter().map(|r| line(r) + "\n").collect())
}

pub fn show(v: &Value) -> String {
    let mut s = String::new();
    write(v, 0, &mut s);
    s
}

fn write(v: &Value, depth: usize, out: &mut String) {
    let pad = "  ".repeat(depth);
    if let Some(t) = plain(v) {
        *out += &format!("{pad}{t}\n");
    } else if let Some(t) = v.as_array().and_then(|a| table(a)) {
        t.lines().for_each(|l| *out += &format!("{pad}{l}\n"));
    } else if let Some(o) = v.as_object() {
        for (k, v) in o {
            match plain(v) {
                Some(t) => *out += &format!("{pad}{k}: {t}\n"),
                None => {
                    *out += &format!("{pad}{k}:\n");
                    write(v, depth + 1, out);
                }
            }
        }
    } else {
        for (i, x) in v.as_array().into_iter().flatten().enumerate() {
            if i > 0 && x.is_object() {
                out.push('\n');
            }
            write(x, depth, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_like_text() {
        let v = json!({ "a": 1, "level": { "value": -6, "unit": "dB" }, "list": [{ "id": "x", "n": null }, { "id": "long", "n": 2, "more": true }], "said": ["One.", "Two."] });
        assert_eq!(show(&v), "a: 1\nlevel: -6 dB\nlist:\n  id    n  more\n  x     -\n  long  2  true\nsaid:\n  One.\n  Two.\n");
    }
}
