use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{Datelike, Local, Timelike};

use crate::ir::Value;

pub fn call(name: &str, args: Vec<Value>, rng_state: &mut u64) -> Result<Value, String> {
    let name = name.to_ascii_uppercase();

    match name.as_str() {
        "LENGTH" => length(args),
        "UPPER" => string_one(args, "UPPER", |s| s.to_uppercase()),
        "LOWER" => string_one(args, "LOWER", |s| s.to_lowercase()),
        "TRIM" => string_one(args, "TRIM", |s| s.trim().to_string()),
        "CONTAINS" => contains(args),
        "REPLACE" => replace(args),
        "SUBSTRING" => substring(args),
        "SPLIT" => split(args),
        "JOIN" => join(args),
        "SORT" => list_one(args, "SORT", |mut v| { v.sort_by(|a,b| a.to_string().cmp(&b.to_string())); v }),
        "REVERSE" => list_one(args, "REVERSE", |mut v| { v.reverse(); v }),
        "ADD" => add(args),
        "REMOVE" => remove(args),
        "CHOICE" | "RANDOM_ITEM" => choice(args, rng_state),
        "SHUFFLE" => shuffle(args, rng_state),
        "RANDOM_INT" => random_int(args, rng_state),
        "TIME" => {
            if !args.is_empty() { return Err("TIME expects no arguments".into()); }
            let now = Local::now();
            Ok(Value::String(format!("{:02}:{:02}:{:02}", now.hour(), now.minute(), now.second())))
        }
        "DATE" => {
            if !args.is_empty() { return Err("DATE expects no arguments".into()); }
            let now = Local::now();
            Ok(Value::String(format!("{:04}-{:02}-{:02}", now.year(), now.month(), now.day())))
        }
        "NOW" => {
            if !args.is_empty() { return Err("NOW expects no arguments".into()); }
            Ok(Value::String(Local::now().to_rfc3339()))
        }
        "YEAR" => date_part(args, "YEAR", |d| d.year() as f64),
        "MONTH" => date_part(args, "MONTH", |d| d.month() as f64),
        "DAY" => date_part(args, "DAY", |d| d.day() as f64),
        "READ_FILE" => read_file(args),
        "WRITE_FILE" => write_file(args),
        "APPEND_FILE" => append_file(args),
        "FILE_EXISTS" => file_exists(args),
        "TO_NUMBER" => to_number(args),
        "TO_STRING" => to_string(args),
        "TO_BOOL" => to_bool(args),
        "TYPE_OF" => type_of(args),
        "JSON_PARSE" => json_parse(args),
        "JSON_STRINGIFY" => json_stringify(args),
        "JSON_GET" => json_get(args),
        "HTTP_GET" => http_get(args),
        "HTTP_POST" => http_post(args),
        _ => math_call(name.as_str(), args),
    }
}

fn string_arg(args: &[Value], name: &str) -> Result<String, String> {
    match args {
        [Value::String(s)] => Ok(s.clone()),
        _ => Err(format!("{} expects 1 string argument", name)),
    }
}

fn string_one(args: Vec<Value>, name: &str, f: impl FnOnce(String) -> String) -> Result<Value, String> {
    Ok(Value::String(f(string_arg(&args, name)?)))
}

fn length(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(s)] => Ok(Value::Number(s.chars().count() as f64)),
        [Value::List(v)] => Ok(Value::Number(v.len() as f64)),
        _ => Err("LENGTH expects a string or list".into()),
    }
}

fn contains(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(text), Value::String(part)] => Ok(Value::Boolean(text.contains(part))),
        [Value::List(values), item] => Ok(Value::Boolean(values.iter().any(|v| v == item))),
        _ => Err("CONTAINS expects a string and string, or list and item".into()),
    }
}

fn replace(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(text), Value::String(from), Value::String(to)] =>
            Ok(Value::String(text.replace(from, to))),
        _ => Err("REPLACE expects text, old text, new text".into()),
    }
}

fn substring(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(text), Value::Number(start), Value::Number(end)] => {
            if *start < 0.0 || *end < *start || start.fract() != 0.0 || end.fract() != 0.0 {
                return Err("SUBSTRING indexes must be non-negative integers with end >= start".into());
            }
            let chars: Vec<char> = text.chars().collect();
            let s = *start as usize;
            let e = (*end as usize).min(chars.len());
            if s > chars.len() { return Err("SUBSTRING start is out of bounds".into()); }
            Ok(Value::String(chars[s..e].iter().collect()))
        }
        _ => Err("SUBSTRING expects text, start, end".into()),
    }
}

fn split(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(text), Value::String(separator)] =>
            Ok(Value::List(text.split(separator).map(|s| Value::String(s.to_string())).collect())),
        _ => Err("SPLIT expects text and separator".into()),
    }
}

fn join(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::List(values), Value::String(separator)] =>
            Ok(Value::String(values.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(separator))),
        _ => Err("JOIN expects a list and separator".into()),
    }
}

fn list_one(args: Vec<Value>, name: &str, f: impl FnOnce(Vec<Value>) -> Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::List(values)] => Ok(Value::List(f(values.clone()))),
        _ => Err(format!("{} expects 1 list argument", name)),
    }
}

fn add(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::List(values), item] => {
            let mut out = values.clone();
            out.push(item.clone());
            Ok(Value::List(out))
        }
        _ => Err("ADD expects a list and an item".into()),
    }
}

fn remove(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::List(values), Value::Number(index)] if *index >= 0.0 && index.fract() == 0.0 => {
            let i = *index as usize;
            if i >= values.len() { return Err("REMOVE index is out of bounds".into()); }
            let mut out = values.clone();
            out.remove(i);
            Ok(Value::List(out))
        }
        _ => Err("REMOVE expects a list and a non-negative integer index".into()),
    }
}

fn next_random(state: &mut u64) -> u64 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
    *state
}

fn random_int(args: Vec<Value>, state: &mut u64) -> Result<Value, String> {
    match args.as_slice() {
        [Value::Number(min), Value::Number(max)] if min.fract() == 0.0 && max.fract() == 0.0 && min <= max => {
            let span = (*max as i64 - *min as i64 + 1) as u64;
            Ok(Value::Number(*min + (next_random(state) % span) as f64))
        }
        _ => Err("RANDOM_INT expects integer min and max".into()),
    }
}

fn choice(args: Vec<Value>, state: &mut u64) -> Result<Value, String> {
    match args.as_slice() {
        [Value::List(values)] if !values.is_empty() => {
            let i = (next_random(state) as usize) % values.len();
            Ok(values[i].clone())
        }
        [Value::List(_)] => Err("CHOICE cannot choose from an empty list".into()),
        _ => Err("CHOICE expects a non-empty list".into()),
    }
}

fn shuffle(args: Vec<Value>, state: &mut u64) -> Result<Value, String> {
    match args.as_slice() {
        [Value::List(values)] => {
            let mut out = values.clone();
            for i in (1..out.len()).rev() {
                let j = (next_random(state) as usize) % (i + 1);
                out.swap(i, j);
            }
            Ok(Value::List(out))
        }
        _ => Err("SHUFFLE expects a list".into()),
    }
}

fn date_part(args: Vec<Value>, name: &str, f: impl FnOnce(chrono::DateTime<Local>) -> f64) -> Result<Value, String> {
    if !args.is_empty() { return Err(format!("{} expects no arguments", name)); }
    Ok(Value::Number(f(Local::now())))
}

fn read_file(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(path)] => fs::read_to_string(path)
            .map(Value::String)
            .map_err(|e| format!("READ_FILE failed: {}", e)),
        _ => Err("READ_FILE expects a path".into()),
    }
}

fn write_file(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(path), Value::String(content)] => {
            fs::write(path, content).map_err(|e| format!("WRITE_FILE failed: {}", e))?;
            Ok(Value::Boolean(true))
        }
        _ => Err("WRITE_FILE expects path and content".into()),
    }
}

fn append_file(args: Vec<Value>) -> Result<Value, String> {
    use std::io::Write;
    match args.as_slice() {
        [Value::String(path), Value::String(content)] => {
            let mut file = fs::OpenOptions::new().create(true).append(true).open(path)
                .map_err(|e| format!("APPEND_FILE failed: {}", e))?;
            file.write_all(content.as_bytes()).map_err(|e| format!("APPEND_FILE failed: {}", e))?;
            Ok(Value::Boolean(true))
        }
        _ => Err("APPEND_FILE expects path and content".into()),
    }
}

fn file_exists(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(path)] => Ok(Value::Boolean(std::path::Path::new(path).exists())),
        _ => Err("FILE_EXISTS expects a path".into()),
    }
}

fn to_number(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::Number(v)] => Ok(Value::Number(*v)),
        [Value::String(s)] => s.trim().parse::<f64>().map(Value::Number)
            .map_err(|_| "TO_NUMBER could not convert the string".into()),
        _ => Err("TO_NUMBER expects a number or numeric string".into()),
    }
}

fn to_string(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [v] => Ok(Value::String(v.to_string())),
        _ => Err("TO_STRING expects 1 argument".into()),
    }
}

fn to_bool(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::Boolean(v)] => Ok(Value::Boolean(*v)),
        [Value::Number(v)] => Ok(Value::Boolean(*v != 0.0)),
        [Value::String(s)] => match s.trim().to_ascii_lowercase().as_str() {
            "true" | "yes" | "1" => Ok(Value::Boolean(true)),
            "false" | "no" | "0" => Ok(Value::Boolean(false)),
            _ => Err("TO_BOOL could not convert the string".into()),
        },
        _ => Err("TO_BOOL expects a boolean, number, or string".into()),
    }
}

fn type_of(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(_)] => Ok(Value::String("STRING".into())),
        [Value::Number(_)] => Ok(Value::String("NUMBER".into())),
        [Value::Boolean(_)] => Ok(Value::String("BOOLEAN".into())),
        [Value::List(_)] => Ok(Value::String("LIST".into())),
        _ => Err("TYPE_OF expects 1 argument".into()),
    }
}

fn value_to_json(value: &Value) -> serde_json::Value {
    match value {
        Value::String(v) => serde_json::Value::String(v.clone()),
        Value::Number(v) => serde_json::Number::from_f64(*v).map(serde_json::Value::Number).unwrap_or(serde_json::Value::Null),
        Value::Boolean(v) => serde_json::Value::Bool(*v),
        Value::List(values) => serde_json::Value::Array(values.iter().map(value_to_json).collect()),
    }
}

fn json_to_value(value: serde_json::Value) -> Result<Value, String> {
    match value {
        serde_json::Value::Null => Ok(Value::String("null".into())),
        serde_json::Value::Bool(v) => Ok(Value::Boolean(v)),
        serde_json::Value::Number(v) => v.as_f64().map(Value::Number).ok_or("JSON number is not supported".into()),
        serde_json::Value::String(v) => Ok(Value::String(v)),
        serde_json::Value::Array(values) => Ok(Value::List(values.into_iter().map(json_to_value).collect::<Result<Vec<_>,_>>()?)),
        serde_json::Value::Object(_) => Ok(Value::String(value.to_string())),
    }
}

fn json_parse(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(text)] => serde_json::from_str::<serde_json::Value>(text)
            .map_err(|e| format!("JSON_PARSE failed: {}", e))
            .and_then(json_to_value),
        _ => Err("JSON_PARSE expects a JSON string".into()),
    }
}

fn json_stringify(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [value] => serde_json::to_string(&value_to_json(value))
            .map(Value::String)
            .map_err(|e| format!("JSON_STRINGIFY failed: {}", e)),
        _ => Err("JSON_STRINGIFY expects 1 argument".into()),
    }
}

fn json_get(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(text), Value::String(path)] => {
            let root: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("JSON_GET failed: {}", e))?;
            let mut current = &root;
            for key in path.split('.') {
                current = current.get(key).ok_or_else(|| format!("JSON_GET could not find '{}'", path))?;
            }
            json_to_value(current.clone())
        }
        _ => Err("JSON_GET expects JSON text and a dot-separated key path".into()),
    }
}

fn http_get(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(url)] => {
            let response = ureq::get(url).call().map_err(|e| format!("HTTP_GET failed: {}", e))?;
            response.into_string().map(Value::String).map_err(|e| format!("HTTP_GET failed: {}", e))
        }
        _ => Err("HTTP_GET expects a URL".into()),
    }
}

fn http_post(args: Vec<Value>) -> Result<Value, String> {
    match args.as_slice() {
        [Value::String(url), Value::String(body)] => {
            let response = ureq::post(url).set("Content-Type", "application/json").send_string(body)
                .map_err(|e| format!("HTTP_POST failed: {}", e))?;
            response.into_string().map(Value::String).map_err(|e| format!("HTTP_POST failed: {}", e))
        }
        _ => Err("HTTP_POST expects URL and body".into()),
    }
}

fn math_call(name: &str, args: Vec<Value>) -> Result<Value, String> {
    let mut nums = Vec::new();
    for arg in args {
        match arg {
            Value::Number(v) => nums.push(v),
            Value::List(values) => for value in values { nums.push(number(value, name)?); },
            _ => return Err(format!("{} expects numbers or a list of numbers", name)),
        }
    }

    let one = |f: fn(f64) -> f64, label: &str, nums: &[f64]| -> Result<Value, String> {
        if nums.len() != 1 { return Err(format!("{} expects 1 argument", label)); }
        Ok(Value::Number(f(nums[0])))
    };

    let result = match name {
        "PI" => { if !nums.is_empty() { return Err("PI expects no arguments".into()); } std::f64::consts::PI }
        "SQRT" => return one(|x| x.sqrt(), "SQRT", &nums),
        "ABS" => return one(|x| x.abs(), "ABS", &nums),
        "SIN" => return one(|x| x.sin(), "SIN", &nums),
        "COS" => return one(|x| x.cos(), "COS", &nums),
        "TAN" => return one(|x| x.tan(), "TAN", &nums),
        "ASIN" => return one(|x| x.asin(), "ASIN", &nums),
        "ACOS" => return one(|x| x.acos(), "ACOS", &nums),
        "ATAN" => return one(|x| x.atan(), "ATAN", &nums),
        "LN" => return one(|x| x.ln(), "LN", &nums),
        "LOG10" => return one(|x| x.log10(), "LOG10", &nums),
        "EXP" => return one(|x| x.exp(), "EXP", &nums),
        "FLOOR" => return one(|x| x.floor(), "FLOOR", &nums),
        "CEIL" => return one(|x| x.ceil(), "CEIL", &nums),
        "ROUND" => return one(|x| x.round(), "ROUND", &nums),
        "SUM" => nums.iter().sum(),
        "MEAN" => { if nums.is_empty() { return Err("MEAN needs at least one value".into()); } nums.iter().sum::<f64>() / nums.len() as f64 }
        "MEDIAN" => { if nums.is_empty() { return Err("MEDIAN needs at least one value".into()); } let mut v=nums.clone(); v.sort_by(|a,b| a.partial_cmp(b).unwrap()); if v.len()%2==0 {(v[v.len()/2-1]+v[v.len()/2])/2.0}else{v[v.len()/2]} }
        "MODE" => { if nums.is_empty() { return Err("MODE needs at least one value".into()); } let mut best=nums[0]; let mut count=0; for candidate in &nums { let c=nums.iter().filter(|v| (**v-*candidate).abs()<1e-12).count(); if c>count {count=c; best=*candidate;} } best }
        "MIN" => *nums.iter().min_by(|a,b| a.partial_cmp(b).unwrap()).ok_or("MIN needs at least one value")?,
        "MAX" => *nums.iter().max_by(|a,b| a.partial_cmp(b).unwrap()).ok_or("MAX needs at least one value")?,
        "RANGE" => { if nums.is_empty(){return Err("RANGE needs at least one value".into());} nums.iter().fold(f64::NEG_INFINITY,|a,&b|a.max(b))-nums.iter().fold(f64::INFINITY,|a,&b|a.min(b)) }
        "COUNT" => nums.len() as f64,
        "AREA_CIRCLE" => { if nums.len()!=1{return Err("AREA_CIRCLE expects radius".into());} std::f64::consts::PI*nums[0]*nums[0] }
        "CIRCUMFERENCE_CIRCLE" => { if nums.len()!=1{return Err("CIRCUMFERENCE_CIRCLE expects radius".into());} 2.0*std::f64::consts::PI*nums[0] }
        "AREA_RECTANGLE" => { if nums.len()!=2{return Err("AREA_RECTANGLE expects width and height".into());} nums[0]*nums[1] }
        "PERIMETER_RECTANGLE" => { if nums.len()!=2{return Err("PERIMETER_RECTANGLE expects width and height".into());} 2.0*(nums[0]+nums[1]) }
        "DISTANCE" => { if nums.len()!=4{return Err("DISTANCE expects x1, y1, x2, y2".into());} ((nums[2]-nums[0]).powi(2)+(nums[3]-nums[1]).powi(2)).sqrt() }
        "PYTHAGORAS" => { if nums.len()!=2{return Err("PYTHAGORAS expects two sides".into());} (nums[0].powi(2)+nums[1].powi(2)).sqrt() }
        "DEGREES" => { if nums.len()!=1{return Err("DEGREES expects radians".into());} nums[0].to_degrees() }
        "RADIANS" => { if nums.len()!=1{return Err("RADIANS expects degrees".into());} nums[0].to_radians() }
        "POW" => { if nums.len()!=2{return Err("POW expects base and exponent".into());} nums[0].powf(nums[1]) }
        "LOG" => { if nums.len()!=2{return Err("LOG expects value and base".into());} nums[0].log(nums[1]) }
        _ => return Err(format!("Unknown standard library function '{}'", name)),
    };
    if !result.is_finite() { return Err(format!("{} produced a non-finite result", name)); }
    Ok(Value::Number(result))
}

fn number(value: Value, label: &str) -> Result<f64, String> {
    match value { Value::Number(value) => Ok(value), _ => Err(format!("{} expects numbers", label)) }
}

